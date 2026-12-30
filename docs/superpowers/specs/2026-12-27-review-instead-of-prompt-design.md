# Review instead of prompt

## Intent and why

Sandbox-It's permission prompts render inside the app. People run sandboxed apps most of the
time with the app closed, so a prompt is either unseen or answered after the runtime's 30 s
timeout — which fails closed. The runtime exposes exactly one ask hook
(`SandboxAskCallback({ host, port })`), so prompts can never cover filesystem, device, seccomp
or credential restrictions, and macOS Seatbelt has no interactive hook for those at all.

Replace prompts with review: denials are recorded, the user reviews them in the Activity tab and
grants or blocks. A guaranteed control surface (the tray) keeps Activity reachable while a
sandboxed app is running.

## Goals

- Remove the prompt feature end to end.
- Guarantee a control surface whenever a sandboxed app is running.
- Make Activity the place to grant and block, with the actions it needs.
- Same behaviour on Linux, WSL2/WSLg and macOS.

## Non-goals

- OS notifications — deferred. The tray badge is the signal for now.
- New ask hooks in `../sandbox-runtime` — engine change, out of scope.
- Session-scoped "allow once".

## Anti-goals

- Prompt storms (an app probing 50 paths gets 50 dialogs).
- A prompt drawn by the sandboxed app itself.
- A second always-on agent duplicating the GUI's session logic.

## Constraints found in the code

- `build_sidecar_args` adds `--ask-network` only when the GUI owns both FDs, and never passes
  `--ask-timeout-ms`, so the runtime default of 30 s applies and fails closed.
- The tray's Quit sets `keep_sessions_on_exit(true)` and exits — the one gesture that removes the
  surface while apps keep running.
- `run_headless_profile` falls back to a standalone sidecar (no FDs, no tray) when no daemon
  socket answers.
- `should_show_window` already shows the window when tray init fails.
- The profile schema has no `deny_unknown_fields`, so dropping `prompts` leaves existing files
  loadable.
- `prompts.alwaysAllowed*` are mirrored into `network.allowedDomains` / `filesystem.allowWrite`;
  `muted*` only suppress an ask that would deny anyway. Both collapse without losing anything.
- Activity entries are already deduped with a `count` and `lastSeen`. Network rows get live
  Allow/Block; file rows get a grant on the group row (next launch, offered as a restart while the
  app runs): read-blocked rows offer Allow read / Allow read and write, write-blocked rows offer
  Allow write / Allow read and write. Write grants also record the path as the app's own data dir
  (identity-protected on preset switches); glob-metacharacter paths are stored literal.

## Approaches

1. **Keep prompts, add a notification surface.** Rejected: drags back the notification-daemon and
   permission matrix, and the 30 s timeout still fails closed.
2. **Remove prompts, guarantee the tray, Activity as the review surface.** Picked — deletion over
   addition, one mechanism on every platform.
3. **Remove prompts, add a separate always-on agent.** Rejected: duplicates the session manager,
   activity store and daemon socket for no new capability.

## Design

### 1. Remove prompts

- `profiles/schema.rs`: drop `PromptsConfig` and `AppProfile.prompts`.
- `sessions.rs`: drop `--ask-network` from `build_sidecar_args`, `AskDecision`,
  `respond_to_ask`, `pending_asks`, `list_pending_asks`, `format_ask_response_json`, and the
  mute path in `handle_sidecar_line`. `send_control_line` stays — live Allow/Block still uses it.
- `activity.rs`: drop `PendingAsk` and the `ask_network` parse branch.
- `lib.rs`: unregister `list_pending_asks` and `respond_to_ask`.
- `tray.rs`: drop `pending_ask_count`, the "N permission prompt(s) waiting…" item and the
  `open-prompts:` actions.
- Frontend: delete `PromptsTab.svelte`, drop the `prompts` tab id/label from `App.svelte`, remove
  the always-allowed indicator from `OverviewTab.svelte` and the AboutPage entry.
- Docs: `profiles.md`, `architecture.md`, `usage.md`.

### 2. Guarantee the surface

- `--run` with no daemon answering starts the GUI hidden and bridges through it as
  `run_with_tray_bridge` already does; if the hidden GUI never answers, fall back to the
  standalone sidecar so the app always starts. The launcher keeps owning stdio,
  so TTY apps are unaffected.
- A GUI started this way exits once it holds no sessions (checked on session removal and once
  at startup, after a short grace period so a launch in flight is not killed) and its window was
  never shown.
- Tray Quit is unavailable while any session is running.
- Known limit: a tray *host* can be missing on Linux (GNOME without AppIndicator, WSLg). Linux/WSLg tray-host probing checks WSL environment indicators and `org.kde.StatusNotifierWatcher` (`IsStatusNotifierHostRegistered`), falling back to showing the window when no tray host is registered; when the probe tooling or session bus itself is unavailable, it fails open.

### 3. Activity as the review surface

- Read-blocked rows get an Allow that writes `allowRead` (the runtime re-allows within
  `denyRead`), and the button is shown for them.
- seccomp rows stay display-only — no grantable rule exists for them.
- Add a search box over targets.
- The tray already badges on `blocked_count > 0`; surface the count in the tray menu text
  (including secondary sessions in the "Other Running Apps" submenu).
- After a filesystem grant while an app is running, Activity offers **Restart**. GUI-launched
  sessions stop and relaunch; bridged `--run` sessions advertising `canRestart` receive
  `BridgeServerMsg::Restart` so the owning CLI process restarts the sidecar in place with
  its TTY still attached. Bridged sessions that do not advertise `canRestart` fall back to the
  GUI path: the bridge stops the sidecar and the app relaunches from the GUI (terminal detached).

## Left to the builder

- How the hidden start is plumbed: a `--run-hidden <id>` flag versus reusing `start_hidden`.
- Where the "last session ended" check lives so it cannot race a launch.