# Update notifications & self-update — design

**Intent:** installed copies of Sandbox-It should not silently fall behind. The app checks GitHub for a newer release, tells the user in-app and in the tray, installs it after an explicit confirmation, and shows the release notes once after the update.

## Goals

- Settings toggle to turn update checking on/off.
- Check at startup and every 5 minutes (only while the toggle is on).
- Persistent banner above the "System & Diagnostics" button: current version → new version, an update button, and a link to the GitHub release.
- Tray: small dot on the global tray icon plus a menu item "0.4.1 → 0.4.2" that starts the same update flow.
- Confirmation dialog before the app restarts to apply the update (continue or stop).
- First launch after an update shows a one-time overlay with the new version's release notes.
- Where the app cannot self-update (deb/rpm installs): the notification is dismissible, and stays dismissed for that version until a newer one appears.

## Non-goals

- No update-channel choice, no silent/auto install, no in-app changelog browser (the GitHub release page is the changelog), no updating of the bundled runtime sidecar separately.

## Constraints

- Tauri self-update works from a macOS `.app` bundle and a Linux **AppImage** only; deb/rpm installs cannot be updated in place.
- Plugin updates require minisign-signed artifacts and a `latest.json` endpoint. Today's releases are unsigned with no `latest.json`, so self-update first becomes available with the release that ships signed artifacts (the next one). deb/rpm users see updates immediately via the GitHub API path.
- The webview CSP forbids external fetches, so all HTTP happens in Rust.
- Release bodies are currently empty (`--generate-notes` had no PRs to summarize); the overlay shows version + release link until real notes exist.

## Approaches

- **A (chosen): tauri-plugin-updater where possible, GitHub API fallback otherwise.** macOS `.app` and Linux AppImage get signed download-and-restart updates; deb/rpm get a version-check banner whose button opens the release page and can be dismissed per version. Matches "start the update → confirm → restart → notes overlay".
- **B (rejected): check-only.** The button always opens the release page and the user installs manually. Simpler (no signing keys), but it does not deliver the restart-to-apply flow the request describes.

## How it gets built (decisions)

- **Rust `updates.rs`**: state (idle / checking / available / downloading / error) with current + latest version, a poll loop (startup + every 5 min via tokio), emits `sandbox-it://update-state` to the frontend. Commands: `get_update_state`, `start_update`, `dismiss_update`.
- **Auto path** (macOS, Linux with `APPIMAGE` set): plugin `check()` against `https://github.com/bramvanoploo/sandbox-it/releases/latest/download/latest.json`; the plugin does the semver comparison, download, signature verification, install. `start_update` shows a native confirmation dialog (plugin-dialog, already a dependency) — one code path for both the banner button and the tray item — then installs and relaunches the app.
- **Fallback path** (deb/rpm): one `reqwest` call to GitHub `releases/latest` for tag, body, and html_url; banner button opens the release page; dismiss stores the version.
- **Settings additions**: `update_checks: bool` (default on — my call, correctable), `dismissed_update_version: string` (fallback-path dismissal, per version), `notes_seen_version: string` (overlay once; empty on first run → no overlay, initialized to the current version, so a fresh install never shows it).
- **Overlay**: modal on the first launch where the stored version differs from the running one; notes rendered as plain text plus a "View on GitHub" link; closing it marks the version seen.
- **Tray**: update dot on the global icon (top-right corner, distinct from the existing bottom-right state dot); menu item only when an update is available and not dismissed. Per-app tray mode hides the global icon, so the dot is not visible there — accepted limitation.
- **Release plumbing**: `bundle.createUpdaterArtifacts: true` + updater `pubkey`/`endpoints` in `tauri.conf.json`; `TAURI_SIGNING_PRIVATE_KEY` secret on the build job; one-time keypair generated without a password (my call — one less secret). The user adds the private key as a repo secret.
- **Tests**: pure `should_notify` logic (dismissed version suppresses until a newer one; toggle off suppresses all), overlay-once logic, tray menu id parsing.

## Left to the builder

Exact restart API and its feature flag, dialog/banner wording, banner styling details, dot position/color, and where the 5-minute loop lives (tokio task vs thread).

## Work size

Small-to-medium feature: one new Rust module, settings fields, tray additions, one banner component + overlay + settings row in the frontend, Cargo/conf/workflow changes, and the one-time keypair setup (user action: add the secret).