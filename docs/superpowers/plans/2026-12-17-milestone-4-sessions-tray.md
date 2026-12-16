# Milestone 4: Native Launchers, Live Sessions, Interactive Prompts, Bounded Activity Log & System Tray

**Goal:** Implement native Linux `.desktop` launcher generation, bounded Activity Log + NDJSON sidecar parser, live `srt-sidecar` session management (`--events-fd`, `--control-fd`, `--ask-network`), the hybrid `--run <profile-id>` launcher bridge, the 5-state System Tray icon/menu, and full frontend live wiring.

**Spec:** `docs/superpowers/specs/2026-12-16-product-ux-and-presets-draft.md` (§4, §5, §6, §7, §8)

## Tasks
1. **Task 1 (`src-tauri/src/launcher.rs`):** Native `.desktop` launcher generation (`install_launcher`, `remove_launcher`).
2. **Task 2 (`src-tauri/src/activity.rs`):** Bounded ring-buffer `ActivityStore` (coalescing + eviction + rotated JSONL) & NDJSON parser (`violation`, `network_allowed`, `ask_network`, lifecycle).
3. **Task 3 (`src-tauri/src/sessions.rs`, `src-tauri/src/bridge.rs`, `src-tauri/src/main.rs`):** Live `SessionManager` (`--events-fd`/`--control-fd`/`--ask-network`), `respond_to_ask`, `allow_blocked_domain`, `restart_unprotected`, and Unix socket `--run` bridge.
4. **Task 4 (`src-tauri/src/tray.rs`):** 5-state 32×32 RGBA shield tray icon renderer + dynamic tray menu.
5. **Task 5 (Frontend Live Wiring):** `sessionsApi`, `AskPromptModal`, live `ActivityTab`, `LaunchTab` shortcut toggle, `OverviewTab` live preset restart, and `App.svelte` status/launch controls.
