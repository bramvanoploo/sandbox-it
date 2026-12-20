# Permission tabs & expert mode — design

Date: 2026-12-18
Status: approved in conversation (Bram: one tab per permissions block, curated child mode, per-profile expert toggle always visible in the tab row; deferral of mitm/TLS and credentials advanced injection confirmed with "Agreed").

## Intent & why

The Permissions tab is a stack of four cards with shallow control: Files & Folders only edits `allowWrite`, Network only exposes modes + domains, and most of the runtime's filesystem/network surface is invisible. Bram wants full (curated) control, organized one block per tab, understandable by a non-technical child — with an opt-in **expert mode** per profile for the technical levers, visible at all times while managing a sandbox.

## Goals

- Replace the single Permissions tab with four focused tabs: **Files & folders**, **Network**, **Hardware & devices**, **Credentials**.
- Files & folders tab covers the full runtime filesystem model: `allowWrite` ("Can edit"), `denyWrite` ("Can't edit"), `denyRead` ("Hidden"), `allowRead` ("Visible even if hidden"), each with the existing folder picker and add/remove rows.
- Per-profile `expertMode` toggle (default off) in the tab row, right-aligned, visible on every tab; when on, each permission tab reveals its expert section.
- Expert mode adds the input-friendly levers: filesystem enforcement off, `allowDevices`, `allowGitConfig`, literal path entries, network local-binding / unix sockets / unauthenticated proxy.
- Validation: serde type errors (bad shapes) fail at save via the existing `saveError` path; semantic expert errors (e.g. invalid `/dev` globs) surface at launch through the session error, as today.

## Non-goals

- Mitm proxy, TLS termination, parent proxy, proxy flags, `filterRequest` — certificate/plumbing-heavy, used by almost nobody; deferred even in expert mode.
- Credentials advanced injection (`injectHosts`, sigv4, awsPairs) — deferred.
- No hot-swap of filesystem rules in a running session (network hot-swap stays as-is; filesystem changes apply on next launch, as today).
- No `customized` flag change when toggling expert mode — it is UI state, not policy.

## Anti-goals

- Expert options shown by default (child mode is the default and the normal state).
- Expert levers that silently weaken guardrails without a warning line (`allowAllUnixSockets` gets one: it exposes docker/dbus sockets).

## Constraints

- Profiles map 1:1 to `SandboxRuntimeConfig`; Rust `schema.rs` is the trust boundary. Existing fields (`filesystem.disabled/allowRead/allowDevices`, network ports/sockets) already deserialize; three small additions are needed: `AppProfile.expert_mode: bool` (serde default false — old profiles load fine), `FilesystemConfig.allow_git_config: Option<bool>`, and literal path entries (`string | { path, literal: true }`, untagged enum).
- Runtime config is `profile.sandbox.clone()` (`store.rs`), so `expertMode` as a sibling of `sandbox` never leaks into the sidecar config.
- 8 tabs total; the nav row needs horizontal scroll on narrow windows.

## Design

**Tabs** (`App.svelte`): `AppTab` becomes `overview | files | network | hardware | credentials | prompts | activity | launch`. Nav: Overview, Files & folders, Network, Hardware & devices, Credentials, Prompts, Activity, Launch. Expert switch at the right end of the nav row (same line, no extra row).

**Files & folders tab** (child mode): four sections in this order — Can edit (`allowWrite`), Can't edit (`denyWrite`, wins over Can edit), Hidden (`denyRead`), Visible even if hidden (`allowRead`, shown only when `denyRead` is non-empty, with a one-line hint). Each row: path + remove; each section: folder picker. The old "Protected sensitive locations (N hidden)" collapse is removed (denyRead is now fully editable). Expert section: per-row "literal" toggle, "No filesystem protection" switch (`filesystem.disabled`, warning), "Allow .git/config writes" (`allowGitConfig`).

**Network tab**: three modes (Offline / Allowed Websites / Open Internet) + domain lists as today, plus a collapsed "Specific ports" section (`allowedPorts`/`deniedPorts`). Expert section: local binding, unauthenticated proxy (warning), unix sockets (`allowAllUnixSockets` warning + `allowUnixSockets` list).

**Hardware & devices tab**: the eight capability switches as today. Expert section: "Extra device paths" (`filesystem.allowDevices`, Linux-only hint).

**Credentials tab**: files, env vars, plaintext injection as today. No expert section.

**Wiring**: `NavigatePayload.tab` union updated; Overview "Customize details…" → `files`; Prompts "Open Permissions" → `files`. Old Files card deleted from `PermissionsTab.svelte`, which is dissolved into the four new components. Docs: `docs/profiles.md` (new fields), `docs/architecture.md` (tab list line).

**Tests**: Rust schema round-trip for `expert_mode` default, `allowGitConfig`, literal entries; one frontend test that toggling expert mode does not set `customized`.

## Approaches

- **(a) One new "Files & folders" tab, Permissions keeps three cards** — smallest diff, but leaves Network/Hardware/Credentials as a stacked card page and doesn't deliver "full control, one block per tab".
- **(b) Four focused tabs + expert toggle — chosen.** Matches Bram's "maybe create a tab for each block", keeps each tab small enough for the child test, and expert mode makes full control honest. Costs: 8 tabs, four new components, three small schema additions.
- Toggle placement: right end of the tab row (Bram's visibility requirement) over above-the-tabs (extra row) or Overview (hidden).

## Left to the builder

Exact expert-section copy and warning wording; whether the literal toggle is a per-row icon or a select; nav overflow styling.

## Implementation update (macOS parity)

- Added macOS Seatbelt capabilities to `schema.rs`, `profile.ts`, `preset-diff.ts`, and `HardwareTab.svelte`: `allowBrowserProcess` (enabled on `web-browser` presets), `allowAppleEvents`, `enableWeakerNetworkIsolation`, and `allowProcessSignals`.
- Added `network.allowMachLookup` in expert mode on `NetworkTab.svelte`.
- Adapted platform-aware copy and visibility across `HardwareTab.svelte`, `NetworkTab.svelte`, `CredentialsTab.svelte` (noting file `mask` degrades to `deny` on macOS), and `FilesTab.svelte`.