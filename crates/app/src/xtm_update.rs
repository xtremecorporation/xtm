//! X-TREME TURBO MANAGER (XTM) auto-updates through Velopack.
//!
//! How it works: VelopackApp runs first at startup (it applies a downloaded
//! update, and handles install/uninstall hooks). While XTM runs, a background
//! thread checks the update feed every 30 seconds, so a newly published
//! release is noticed quickly. When one is found, the app shows a prompt:
//! "Download and install now" downloads and restarts into the new version;
//! "Install later" downloads in the background and Velopack applies it when
//! XTM closes, so the next open is the new version.
//!
//! Hosting (Rayhan's decision, 2026-12-03): everything lives on GitHub.
//! The update feed is the GitHub Releases of XTM's own repo
//! (UPDATE_FEED_URL below, read through Velopack's GithubSource). Each
//! release carries the `vpk pack` output as assets — releases.win.json,
//! the *-full.nupkg package and the Setup.exe installer — produced by the
//! repo's Release Windows GitHub Actions workflow when a v* tag is pushed
//! (or the workflow is run manually). So publishing a new version on
//! GitHub is all it takes: installed copies notice it on the next poll
//! and offer the prompt above. There is no true server "push": the
//! 30-second polling is the mechanism that notices a published update.
//! Note: unauthenticated GitHub API checks are rate-limited per IP, so an
//! occasional check may fail and simply succeed on a later poll.
//!
//! A portable (zip) copy cannot self-update: only a copy installed with
//! the Velopack Setup.exe can. For testing, the XTM_UPDATE_FEED_URL
//! environment variable overrides the feed and also accepts a local
//! folder path holding `vpk pack` output.

use std::sync::Mutex;
use std::time::Duration;

use crate::dialogs::{Outcome, window};
use crate::winui::{self, ButtonKind, r};

/// The GitHub repository whose Releases host XTM's Velopack update feed
/// (releases.win.json + *-full.nupkg + Setup.exe assets, produced by the
/// Release Windows workflow). Read through Velopack's GithubSource.
pub const UPDATE_FEED_URL: &str = "https://github.com/xtremecorporation/xtm";

/// How often the running app checks the feed for a new release.
const CHECK_EVERY: Duration = Duration::from_secs(30);

fn feed() -> String {
    if let Ok(v) = std::env::var("XTM_UPDATE_FEED_URL") {
        let v = v.trim().to_owned();
        if !v.is_empty() {
            return v;
        }
    }
    UPDATE_FEED_URL.to_owned()
}

/// A found update waiting for the user's choice.
#[cfg(not(target_os = "android"))]
struct Pending {
    version: String,
    info: Box<velopack::UpdateInfo>,
}

#[cfg(not(target_os = "android"))]
static PENDING: Mutex<Option<Pending>> = Mutex::new(None);
/// A one-line result for the user (manual check answer, errors, progress).
static STATUS: Mutex<Option<String>> = Mutex::new(None);
static POLLER: std::sync::Once = std::sync::Once::new();

/// Velopack's startup logic: the very first thing in main(). Applies a
/// downloaded update and handles Velopack's install/uninstall hooks.
pub fn run_startup() {
    #[cfg(not(target_os = "android"))]
    velopack::VelopackApp::build().run();
}

/// Start the background update poller (once, in the running app instance).
pub fn start_poller() {
    POLLER.call_once(|| {
        std::thread::Builder::new()
            .name("xtm-update".into())
            .spawn(|| {
                loop {
                    check_once(false);
                    std::thread::sleep(CHECK_EVERY);
                }
            })
            .ok();
    });
}

/// Help → Check for updates...: check now and report through the notice.
pub fn check_now() {
    std::thread::Builder::new()
        .name("xtm-update-check".into())
        .spawn(|| check_once(true))
        .ok();
}

/// The version of a found update waiting for the user's choice, if any.
pub fn pending_version() -> Option<String> {
    #[cfg(not(target_os = "android"))]
    {
        PENDING.lock().ok()?.as_ref().map(|p| p.version.clone())
    }
    #[cfg(target_os = "android")]
    None
}

/// Take the latest one-line update status, if any.
pub fn take_status() -> Option<String> {
    STATUS.lock().ok()?.take()
}

fn set_status(s: String) {
    if let Ok(mut slot) = STATUS.lock() {
        *slot = Some(s);
    }
}

#[cfg(not(target_os = "android"))]
fn manager(feed: &str) -> Result<velopack::UpdateManager, velopack::Error> {
    if feed.contains("github.com/") {
        // The published feed: GitHub Releases of XTM's repo. No access
        // token (public repo) and stable releases only (no prereleases).
        velopack::UpdateManager::new(
            velopack::sources::GithubSource::new(feed, None, false),
            None,
            None,
        )
    } else if feed.starts_with("http://") || feed.starts_with("https://") {
        velopack::UpdateManager::new(velopack::sources::HttpSource::new(feed), None, None)
    } else {
        // A local folder (testing a feed before publishing it).
        velopack::UpdateManager::new(velopack::sources::FileSource::new(feed), None, None)
    }
}

fn check_once(manual: bool) {
    #[cfg(target_os = "android")]
    {
        let _ = manual;
    }
    #[cfg(not(target_os = "android"))]
    {
        if PENDING.lock().map(|p| p.is_some()).unwrap_or(false) {
            return;
        }
        let feed = feed();
        let um = match manager(&feed) {
            Ok(um) => um,
            Err(e) => {
                // A portable copy (not installed by the Velopack Setup.exe)
                // lands here: it cannot self-update.
                tracing::info!("xtm update: not a Velopack install ({e})");
                if manual {
                    set_status(
                        "This copy was not installed with the XTM installer, so it cannot \
                         update itself. Install XTM with Setup.exe to get automatic updates."
                            .into(),
                    );
                }
                return;
            }
        };
        match um.check_for_updates() {
            Ok(velopack::UpdateCheck::UpdateAvailable(info)) => {
                let version = info.TargetFullRelease.Version.clone();
                tracing::info!("xtm update available: {version}");
                if let Ok(mut slot) = PENDING.lock() {
                    *slot = Some(Pending { version, info });
                }
            }
            Ok(_) => {
                if manual {
                    set_status(format!(
                        "You have the latest version of X-TREME TURBO MANAGER ({}).",
                        crate::help::VERSION
                    ));
                }
            }
            Err(e) => {
                tracing::warn!("xtm update check failed: {e}");
                if manual {
                    set_status(format!("Updates could not be checked: {e}"));
                }
            }
        }
    }
}

/// "Download and install now": download, apply, and restart into the update.
pub fn install_now() {
    #[cfg(not(target_os = "android"))]
    {
        let Some(pending) = PENDING.lock().ok().and_then(|mut p| p.take()) else {
            return;
        };
        std::thread::Builder::new()
            .name("xtm-update-now".into())
            .spawn(move || {
                let feed = feed();
                let result = manager(&feed).and_then(|um| {
                    set_status(format!("Downloading XTM {}...", pending.version));
                    um.download_updates(&pending.info, None)?;
                    um.apply_updates_and_restart(&*pending.info)
                });
                if let Err(e) = result {
                    set_status(format!("The update couldn't be installed: {e}"));
                }
            })
            .ok();
    }
}

/// "Install later": download in the background; Velopack applies it when
/// XTM closes, so the next open is the new version.
pub fn install_later() {
    #[cfg(not(target_os = "android"))]
    {
        let Some(pending) = PENDING.lock().ok().and_then(|mut p| p.take()) else {
            return;
        };
        std::thread::Builder::new()
            .name("xtm-update-later".into())
            .spawn(move || {
                let feed = feed();
                let result = manager(&feed).and_then(|um| {
                    um.download_updates(&pending.info, None)?;
                    um.wait_exit_then_apply_updates(
                        &*pending.info,
                        true,
                        false,
                        Vec::<String>::new(),
                    )
                });
                match result {
                    Ok(()) => set_status(format!(
                        "XTM {} is downloaded and will be installed when XTM closes; \
                         the next open is the new version.",
                        pending.version
                    )),
                    Err(e) => set_status(format!("The update couldn't be downloaded: {e}")),
                }
            })
            .ok();
    }
}

/// What the user chose in the update prompt.
pub enum Choice {
    Now,
    Later,
}

/// The in-app update prompt: download and install now, or install later.
pub struct Prompt {
    version: String,
}

impl Prompt {
    pub fn new(version: String) -> Self {
        Prompt { version }
    }

    pub fn show(&mut self, ctx: &egui::Context) -> Outcome<Choice> {
        let version = self.version.clone();
        window(
            ctx,
            "xtm-update",
            "Update available",
            [440.0, 150.0],
            false,
            winui::BG(),
            |ui, o| {
                let p = ui.painter().clone();
                let ink = winui::TEXT();
                let line = format!(
                    "X-TREME TURBO MANAGER {version} is available. You have version {}.",
                    crate::help::VERSION
                );
                winui::paragraph(&p, o.x + 11.0, o.y + 24.0, &line, ink, o.x + 429.0, 13.0);
                winui::paragraph(
                    &p,
                    o.x + 11.0,
                    o.y + 58.0,
                    "Install now downloads the update and restarts XTM. Install later \
                     downloads it in the background and installs it when XTM closes.",
                    winui::MUTED(),
                    o.x + 429.0,
                    13.0,
                );
                let now = winui::button(
                    ui,
                    r(o, 118.0, 114.0, 190.0, 21.0),
                    "Download and install now",
                    ButtonKind::Normal,
                    true,
                    None,
                )
                .clicked();
                let later = winui::button(
                    ui,
                    r(o, 316.0, 114.0, 113.0, 21.0),
                    "Install later",
                    ButtonKind::Normal,
                    false,
                    None,
                )
                .clicked();
                if now {
                    Outcome::Done(Choice::Now)
                } else if later || winui::escape_pressed(ui) {
                    Outcome::Done(Choice::Later)
                } else {
                    Outcome::Open
                }
            },
        )
    }
}
