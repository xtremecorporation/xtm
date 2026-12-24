<p align="center">
  <img src="assets/banner.png" alt="X-TREME TURBO MANAGER — fox logo with a download arrow" width="920">
</p>

<h3 align="center">Fast, modern downloads. Free and open source.</h3>

<p align="center">
  🌐 <a href="https://xtcorp.pro.bd/"><b>xtcorp.pro.bd</b></a> — X-TREME CORPORATION
</p>

<p align="center">
  <img src="https://img.shields.io/badge/license-GPL--3.0--or--later-orange?style=flat-square" alt="GPL-3.0-or-later license">
  <img src="https://img.shields.io/badge/built%20with-Rust-dea584?style=flat-square&logo=rust&logoColor=white" alt="Built with Rust">
  <img src="https://img.shields.io/badge/UI-egui-2a78d6?style=flat-square" alt="egui UI">
  <img src="https://img.shields.io/badge/platform-Windows%20x64-2a78d6?style=flat-square" alt="Windows x64">
  <img src="https://img.shields.io/badge/status-in%20development-yellow?style=flat-square" alt="In development">
</p>

<p align="center">
  Segmented multi-connection downloads · pause &amp; resume · queues &amp; scheduler ·
  browser integration · torrent &amp; video downloads · automatic updates
</p>

> **X-TREME TURBO MANAGER (XTM)** is a fork of
> **[Mister Download Manager](https://github.com/anefzaoui/misterdownloadmanager)**
> by **Ahmed Nefzaoui**, rebranded and developed further by
> **X-TREME CORPORATION**. Full credit for the original work goes to the
> upstream author and contributors — see [ATTRIBUTION.md](ATTRIBUTION.md).

| 🚀 [Download](#download) | ✨ [Features](#features) | 🧩 [Browser extension](#browser-extension) | 🔄 [Auto-update](#automatic-updates) | 🛠️ [Build from source](#build-from-source) |
| --- | --- | --- | --- | --- |

## Free Windows download manager — X-TREME TURBO MANAGER

Looking for a **free download manager for Windows** — a fast IDM alternative with segmented downloads and pause/resume? **X-TREME TURBO MANAGER (XTM)** is a free, open-source Windows x64 download manager by X-TREME CORPORATION: multi-connection segmented downloads, resume after a connection drop, download queues, a scheduler, speed limits and browser integration, in a small portable app with automatic updates.

- **Product page (features and download):** https://xtcorp.pro.bd/products/x-treme-turbo-manager
- **Project breakdown (why we built it, what it does, current status):** https://xtcorp.pro.bd/projects/x-treme-turbo-manager

### More from X-TREME CORPORATION

- **[X-TREME PLAY'S](https://xtcorp.pro.bd/products/x-treme-plays)** — free Windows media player and music companion with a soundboard, offline downloads and Discord audio sharing.
- **[X-TREME FORECAST](https://xtcorp.pro.bd/products/x-treme-forecast)** — free Android weather app for Bangladesh with live rain radar, alerts and air quality, in English and Bangla.
- **[X-TREME TURBO MANAGER](https://xtcorp.pro.bd/products/x-treme-turbo-manager)** — free Windows download manager with segmented, resumable downloads, queues and a scheduler.
- **[Neko](https://xtcorp.pro.bd/products/neko)** — free Discord AI agent bot: connect ChatGPT, Claude or Gemini with your own API key and let your AI build and manage your Discord server.
- **[X-TREME RUN'S](https://xtcorp.pro.bd/products/x-treme-run-s)** — free link shortener with QR codes and click tracking at [xtr.asf.run](https://xtr.asf.run), plus 56 free online tools.

Made with ❤️ in Bangladesh by [X-TREME CORPORATION](https://xtcorp.pro.bd).

---

## Why XTM?

**The familiar download-manager window you already know — with X-TREME branding,
a fox logo, and automatic updates built in.**

XTM keeps the proven Mister Download Manager engine and interface — toolbar,
categories, download list, per-connection progress window, scheduler and
options — and adds X-TREME CORPORATION's branding, packaging and a
Velopack-based in-app updater, so new versions reach you without reinstalling.

## Features

### Download engine

| Feature | What it does |
| --- | --- |
| ⚡ **Segmented downloads** | Files are split across multiple connections, with dynamic re-segmentation when a connection frees up. |
| ⏸️ **Pause &amp; resume** | Stop a download and continue it later — even after restarting the app. |
| 🗂️ **Categories** | Downloads sorted by type, each category with its own folder and customizable columns. |
| 📋 **Queues &amp; scheduler** | Organize downloads into queues and schedule them to run when you want. |
| 🎚️ **Speed limits** | Limit one download or all of them, so downloads don't take all your bandwidth. |
| 🌐 **Protocols** | HTTP, HTTPS and FTP, plus an aria2-compatible RPC interface for other tools. |

### Media, torrent &amp; browser

| Feature | What it does |
| --- | --- |
| 🧩 **Browser integration** | Chrome/Firefox extension plus a native messaging host captures downloads from the browser. |
| 🎬 **Video &amp; media** | Download videos and image galleries, powered by yt-dlp / ffmpeg / gallery-dl tooling. |
| 🧲 **Torrent support** | Built-in torrent engine (librqbit) for magnet links and `.torrent` files. |
| 🖱️ **Right-click capture** | "Download with X-TREME TURBO MANAGER" from the browser's context menu. |

### Experience

| Feature | What it does |
| --- | --- |
| 🦊 **XTM branding** | X-TREME TURBO MANAGER name and fox logo throughout the app and extension. |
| 🔄 **Automatic updates** | Velopack in-app updater — install now, or later and it applies on next launch. |
| 🌍 **Many languages** | Including Bangla, inherited from upstream translations. |
| 🌙 **Themes** | Dark mode and theme support. |
| ⌨️ **Command line &amp; MCP** | CLI tool and an MCP server so scripts and AI assistants can manage downloads. |

## Platform status

XTM is under active development. Windows comes first; the other platforms
follow after the Windows build is checked and polished.

| Platform | Status |
| --- | --- |
| 🪟 Windows (x64) | ✅ First build prepared — in testing |
| 🧩 Browser extension (Chrome / Firefox) | ✅ Rebranded — host connection being matched to the app |
| 🐧 Linux | 🔜 Planned |
| 🍎 macOS | 🔜 Planned |
| 📱 Android | 🔜 Planned |

## Download

Release builds will be published on this repository's
[Releases](https://github.com/xtremecorporation/XTM/releases)
page once the first Windows build passes testing.

> [!NOTE]
> Windows may say *"Windows protected your PC"* the first time, because this
> early version isn't code-signed yet. Click **More info**, then **Run anyway**.

## Browser extension

The XTM browser extension (Chromium MV3 + Firefox) catches downloads from your
browser and hands them to the desktop app through a native messaging host
(`xtm-nmhost`). It carries the XTM name and fox logo, with the same
functionality as upstream.

Until a store listing exists, it can be loaded manually:
`chrome://extensions` → enable **Developer mode** → **Load unpacked** →
choose the extension folder.

## Automatic updates

XTM uses [Velopack](https://velopack.io/) for in-app updates:

1. The app checks the update feed on launch and periodically while running.
2. When a new version is published, a prompt offers **Install now** or
   **Install later**.
3. Choosing **later** downloads the update in the background and applies it
   automatically the next time the app opens — no manual reinstall.

## Screenshots

<!-- TODO: add real XTM screenshots here once the Windows build is checked on a PC.
     Do not use upstream Mister Download Manager screenshots as XTM screenshots. -->

Screenshots of XTM itself are coming soon, once the first Windows build has
been checked on a real PC.

<p align="center">
  <img src="assets/logo.png" alt="X-TREME TURBO MANAGER fox logo" width="180">
</p>

## Build from source

XTM is written in **Rust** (edition 2024) with the **egui** UI framework
(forked egui/winit/wgpu, as in upstream).

```bash
# Clone
git clone https://github.com/xtremecorporation/XTM.git
cd XTM

# Build (release)
cargo build --release
```

This produces the app (`xtm`), the command-line tool (`xtm-cli`), the MCP
server (`xtm-mcp`) and the browser native messaging host (`xtm-nmhost`).

> Note: the full source tree is being imported into this repository. Until that
> import lands, this repository contains the project documentation, artwork
> and license.

## Contributing

Issues and pull requests are welcome. Please keep changes focused, and note
that XTM tracks its upstream, Mister Download Manager — upstream improvements
are merged in regularly, so fixes that belong upstream are best sent there too.

## License

XTM is free software, licensed under the **GNU General Public License v3.0 or
later** (GPL-3.0-or-later), the same license as Mister Download Manager.
See [LICENSE](LICENSE) for the full text.

## Credits

- **[Mister Download Manager](https://github.com/anefzaoui/misterdownloadmanager)**
  — the original project by **Ahmed Nefzaoui** and contributors. XTM would not
  exist without it. See [ATTRIBUTION.md](ATTRIBUTION.md) for full credits.
- **X-TREME CORPORATION** — XTM branding, fox logo, packaging, auto-update
  integration and ongoing development.
- The open-source libraries XTM is built on, including Rust, egui, librqbit,
  yt-dlp, ffmpeg, gallery-dl and Velopack.

---

<p align="center">
  <b>X-TREME TURBO MANAGER (XTM)</b> — by X-TREME CORPORATION 🦊
</p>
