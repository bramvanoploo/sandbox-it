# Milestone 5: macOS Platform Adapter (Phase 2)

**Goal:** Implement the macOS platform adapter (`MacOSPlatformAdapter`) for `.app` bundle discovery (`Info.plist` + `.icns`) and wrapper `.app` launcher generation in `~/Applications/` invoking `sandbox-it --run <profile-id>`, plus macOS launcher/TCC guidance in the UI.

**Spec:** `docs/HANDOFF.md` (§4.2 `MacOSPlatformAdapter`) & `docs/superpowers/specs/2026-12-16-product-ux-and-presets-draft.md` (§8)

## Tasks
1. **Task 1 (`src-tauri/src/macos_discovery.rs`, `discovery.rs`, `lib.rs`):** Cross-platform-tested `.app` bundle scanner parsing XML/binary `Info.plist` (`CFBundleName`, `CFBundleExecutable`, `CFBundleIconFile`, `LSApplicationCategoryType`) and skipping Sandbox-It wrappers, dispatched on macOS.
2. **Task 2 (`src-tauri/src/macos_launcher.rs`, `launcher.rs`, `lib.rs`):** Wrapper `.app` bundle generator in `~/Applications/` (`Info.plist`, copied `.icns`, executable `Contents/MacOS/launcher` invoking `sandbox-it --run <id>` for GUI or Terminal.app `osascript` for TUI/CLI), dispatched on macOS.
3. **Task 3 (`LaunchTab.svelte`, `App.svelte`):** macOS-aware shortcut description and TCC permissions note.
