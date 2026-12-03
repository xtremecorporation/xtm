#!/usr/bin/env bash
# XTM branding guardrail — run after merging upstream Mister Download Manager.
#
# Design: XTM branding (name, fox logo, exe names, Velopack updater) lives in
# our own commits on main, separate from upstream code, so a normal merge
# preserves it. This script does NOT rewrite upstream code wholesale. It
# verifies the branding markers survived the merge and re-applies the few
# safe, mechanical bits. If upstream refactored something the branding
# depends on, this script FAILS LOUDLY so a human reviews — it never
# force-overwrites and never silently ships MDM branding as XTM.
#
# Exit 0 = branding intact. Exit 1 = branding broken/missing, review needed.
set -uo pipefail

cd "$(git rev-parse --show-toplevel)"
errors=0
warnings=0

fail() { echo "::error::BRANDING: $1"; errors=$((errors + 1)); }
warn() { echo "::warning::BRANDING: $1"; warnings=$((warnings + 1)); }
ok()   { echo "ok: $1"; }

check_file() { # path, description
  if [ -f "$1" ]; then ok "$2 ($1)"; else fail "$2 missing: $1"; fi
}

check_contains() { # pattern, path-glob-dir, description
  if grep -rqs -- "$1" $2; then ok "$3"; else fail "$3 — '$1' not found in $2"; fi
}

echo "== XTM branding check =="

# --- Velopack updater (ours; upstream has no such file) -------------------
check_file "crates/app/src/xtm_update.rs" "Velopack updater module"
check_contains "UPDATE_FEED_URL" "crates/app/src/xtm_update.rs" "Velopack feed URL constant"

# --- Fox logo / app icon ----------------------------------------------------
check_file "crates/app/assets/icons/app/xtm.ico" "XTM app icon (.ico)"
check_file "assets/banner.png" "Repo banner" || true
# Banner/logo are also kept as .b64 because of snapshot-push limits; restore
# the real PNGs from them if a merge dropped the binaries.
for img in assets/banner.png assets/logo.png; do
  if [ ! -f "$img" ] && [ -f "$img.b64" ]; then
    base64 -d "$img.b64" > "$img" && ok "restored $img from $img.b64"
  fi
done

# --- Product name in the app ------------------------------------------------
check_contains "X-TREME TURBO MANAGER" "crates/app/src" "XTM product name in app source"

# --- exe names: launchers/helpers must look up xtm*, never upstream names ---
if grep -rqs "misterdownloadmanager\.exe" crates/; then
  fail "upstream exe name 'misterdownloadmanager.exe' is back in crates/ — exe lookup must use xtm.exe / xtm-cli.exe / xtm-mcp.exe / xtm-nmhost.exe"
  grep -rn "misterdownloadmanager\.exe" crates/ | head -20
else
  ok "no upstream exe-name lookups in crates/"
fi
check_contains "xtm\.exe" "crates/" "xtm.exe name referenced in code"

# --- Browser native-messaging host (extension expects our host name) -------
# Known pending item: app-side host registration must use
# com.xtremeturbomanager.host to match the XTM extension. Warn, don't fail,
# until that rename lands on main; then promote this to a hard check.
if grep -rqs "com\.xtremeturbomanager\.host" crates/; then
  ok "native-messaging host name com.xtremeturbomanager.host present"
else
  warn "com.xtremeturbomanager.host not found in crates/ yet (app-side host rename pending)"
fi

# --- Leftover upstream name in UI strings (new upstream features) ----------
# Attribution/credit lines legitimately mention Mister Download Manager;
# anything else is probably a new upstream UI string that needs rebranding.
leftover="$(grep -rn "Mister Download Manager" crates/app/src 2>/dev/null \
  | grep -viE "fork of|based on|credit|attribution|upstream|original" | head -20 || true)"
if [ -n "$leftover" ]; then
  warn "possible un-rebranded upstream UI strings (review manually):"
  echo "$leftover"
else
  ok "no obvious un-rebranded upstream UI strings"
fi

# --- Attribution must survive (GPL + credit to Ahmed Nefzaoui) -------------
check_file "ATTRIBUTION.md" "Upstream attribution file"
check_file "LICENSE" "GPL license file"
check_contains "Ahmed Nefzaoui" "ATTRIBUTION.md" "upstream author credit"

echo "== branding check done: $errors error(s), $warnings warning(s) =="
[ "$errors" -eq 0 ]
