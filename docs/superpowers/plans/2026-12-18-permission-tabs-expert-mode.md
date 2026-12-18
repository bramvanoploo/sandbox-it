# Permission tabs & expert mode Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Replace the Permissions tab with four focused tabs (Files & folders, Network, Hardware & devices, Credentials) exposing the curated runtime sandbox surface, plus a per-profile expert toggle in the tab row that reveals technical levers.

**Architecture:** Rust profile schema gains three small additions (`expert_mode`, `allow_git_config`, literal path entries); frontend types mirror them, four new tab components replace `PermissionsTab.svelte`, and `App.svelte` wires the tab list and the expert switch. Saved config shape is unchanged for child mode — expert mode only reveals UI.

**Tech Stack:** Tauri v2 (Rust backend, serde), Svelte 5 runes, shadcn-svelte, vitest, cargo test.

**Spec:** `docs/superpowers/specs/2026-12-18-permission-tabs-expert-mode-design.md`

## Global Constraints

- No new dependencies. Svelte 5 runes + shadcn-svelte components already in use.
- `expertMode` is UI-only: it lives on `AppProfile` next to `sandbox`; the runtime config is `profile.sandbox.clone()` (`store.rs`), so it must never enter `sandbox`.
- Toggling expert mode must NOT set `customized` (policy flag); all other tab edits keep setting `customized = true` as today.
- Deferred even in expert mode: mitm proxy, TLS termination, parent proxy, proxy flags, credentials advanced injection (`injectHosts`, sigv4, awsPairs).
- Expert controls for `filesystem.disabled` and `network.allowAllUnixSockets` carry a one-line warning each (they weaken guardrails).
- Child mode is the default for existing profiles (`expert_mode` serde default false).
- Filesystem changes apply on next launch (no hot-swap); network hot-swap stays as-is.
- Checks: `pnpm check` (svelte-check), `pnpm test` (vitest), `cargo test` in `src-tauri/`.

## Review Focus

1. Old profile JSON without `expertMode` must load as child mode — pinned by Task 1 test `test_expert_mode_defaults_to_false`.
2. Literal entries must reach the runtime as `{"path": …, "literal": true}` and prompt pruning must match them by path — pinned by Task 1 tests `test_literal_entry_roundtrip`, `test_invariants_keep_literal_write_prompts`.
3. Toggling expert mode must not mark the profile customized (preset-switch warnings rely on `customized`) — pinned by Task 2 test in `profile-edit.test.ts`.
4. Invalid port input must error via `saveError`, not silently drop — pinned by Task 2 tests in `utils.test.ts`.
5. `filesystem.disabled: true` must still skip the app-data allow-write injection (existing guard in `store.rs`) — pinned by Task 1 test `test_app_data_write_skipped_when_disabled`.

---

### Task 1: Rust schema additions

**Files:**
- Modify: `src-tauri/src/profiles/schema.rs`
- Modify: `src-tauri/src/profiles/store.rs`
- Test: `src-tauri/src/profiles/schema.rs` (tests module)

**Interfaces:**
- Consumes: existing `AppProfile`, `FilesystemConfig`, `sync_profile_invariants`, `ensure_runtime_app_data_allow_write`.
- Produces: `FilesystemPathEntry` enum (`Plain(String)` | `Literal { path: String, literal: bool }`, untagged), `entry_path(&FilesystemPathEntry) -> &str`, `FilesystemConfig.allow_git_config: Option<bool>`, `AppProfile.expert_mode: bool`. All four list fields (`deny_read`, `allow_read`, `allow_write`, `deny_write`) become `Vec<FilesystemPathEntry>` (`allow_read` stays `Option<…>`).

- [ ] **Step 1: Write the failing tests** in `schema.rs` tests module (use existing `sample_profile()`):

```rust
#[test]
fn test_expert_mode_defaults_to_false() {
    let mut p = sample_profile();
    p.expert_mode = true;
    let mut json = serde_json::to_value(&p).unwrap();
    json.as_object_mut().unwrap().remove("expertMode"); // old profile shape
    let back: AppProfile = serde_json::from_value(json).unwrap();
    assert!(!back.expert_mode);
}

#[test]
fn test_literal_entry_roundtrip() {
    let mut p = sample_profile();
    p.sandbox.filesystem.allow_write
        .push(FilesystemPathEntry::Literal { path: "~/.ssh".into(), literal: true });
    let json = serde_json::to_value(&p).unwrap();
    assert_eq!(json["sandbox"]["filesystem"]["allowWrite"][0],
        serde_json::json!({"path": "~/.ssh", "literal": true}));
    assert_eq!(serde_json::from_value::<AppProfile>(json).unwrap(), p);
}

#[test]
fn test_invariants_keep_literal_write_prompts() {
    let mut p = sample_profile();
    p.sandbox.filesystem.allow_write
        .push(FilesystemPathEntry::Literal { path: "~/x".into(), literal: true });
    p.prompts.always_allowed_filesystem = vec!["~/x".into(), "/nope".into()];
    sync_profile_invariants(&mut p);
    assert_eq!(p.prompts.always_allowed_filesystem, vec!["~/x".to_string()]);
}

#[test]
#[cfg(target_os = "linux")]
fn test_app_data_write_skipped_when_disabled() {
    let mut cfg = SandboxRuntimeConfig::default();
    cfg.filesystem.disabled = Some(true);
    ensure_runtime_app_data_allow_write("p", &mut cfg);
    assert!(cfg.filesystem.allow_write.is_empty());
}
```

- [ ] **Step 2: Run to verify failure** — `cargo test --manifest-path src-tauri/Cargo.toml profiles::schema` → FAIL (fields/enum don't exist).

- [ ] **Step 3: Implement** in `schema.rs`: add `#[serde(untagged)] pub enum FilesystemPathEntry` with `Plain(String)` and `Literal { path: String, literal: bool }`; add `pub fn entry_path(entry: &FilesystemPathEntry) -> &str` returning the inner string for both variants; change the four filesystem list fields to `Vec<FilesystemPathEntry>` (`allow_read` stays `Option`); add `allow_git_config: Option<bool>` with `skip_serializing_if = "Option::is_none"`; add `expert_mode: bool` with `#[serde(default)]` to `AppProfile`; add `Default` to `SandboxRuntimeConfig`'s derive (its member configs already derive it; the Task 1 test constructs it with `::default()`). Update `sync_profile_invariants` prompt matching to compare `entry_path(p)` against the prompt string.

- [ ] **Step 4: Fix the two string comparisons in `store.rs`** — `ensure_runtime_app_data_allow_write` (compare via `entry_path`, push `FilesystemPathEntry::Plain(path_str)`) and any other `.allow_write`/`.allow_read` equality checks.

- [ ] **Step 5: Run tests** — `cargo test --manifest-path src-tauri/Cargo.toml` → PASS (new + existing, incl. `test_merged_delta_config_passes_srt_sidecar_zod_check`).

- [ ] **Step 6: Commit** — `git add src-tauri/src/profiles && git commit -m "feat(profiles): expert mode, allowGitConfig, literal path entries"`.

### Task 2: Frontend types & edit helpers

**Files:**
- Modify: `src/lib/types/profile.ts`
- Modify: `src/lib/utils.ts`
- Create: `src/lib/components/tabs/profile-edit.ts`
- Test: `src/lib/utils.test.ts` (create), `src/lib/components/tabs/profile-edit.test.ts` (create)

**Interfaces:**
- Consumes: Task 1's stored shapes (`expertMode`, `allowGitConfig`, entry unions).
- Produces: `FilesystemPathEntry` TS type, `entryPath(e)`, `parsePortList(input: string): number[] | null` (empty string → `[]`; any non-integer or out-of-range 1–65535 → `null`), `cloneProfile(p)`, `persistProfile(mutated)` (sets `customized = true`, saves), `saveExpertMode(profile, enabled)` (clone, set `expertMode`, save WITHOUT touching `customized`).

- [ ] **Step 1: Write failing tests.** `utils.test.ts`: `entryPath` for both forms; `parsePortList('80, 443') → [80,443]`, `'' → []`, `'80,abc' → null`, `'0' → null`, `'70000' → null`. `profile-edit.test.ts` (mock `$lib/api/profiles` like `wrappers.test.ts` mocks invoke): `saveExpertMode` saves with `customized` unchanged (false) and `expertMode` set; `persistProfile` sets `customized = true`.
- [ ] **Step 2: Run to verify failure** — `pnpm test` → FAIL (not exported).
- [ ] **Step 3: Implement.** `profile.ts`: `export type FilesystemPathEntry = string | { path: string; literal: true };`, switch the four list fields, add `allowGitConfig?: boolean` to `FilesystemConfig` and `expertMode?: boolean` to `AppProfile`. `utils.ts`: add `entryPath` and `parsePortList`. `profile-edit.ts`: the three functions above (clone via JSON round-trip as `PermissionsTab` does today).
- [ ] **Step 4: Run** — `pnpm test && pnpm check` → PASS.
- [ ] **Step 5: Commit** — `git add src/lib && git commit -m "feat(types): filesystem entry unions, port parsing, profile edit helpers"`.

### Task 3: Files & folders tab

**Files:**
- Create: `src/lib/components/tabs/FilesTab.svelte`

**Interfaces:**
- Consumes: `profile`, `expertMode: boolean`, `onUpdated` props; `cloneProfile`/`persistProfile` from Task 2; `entryPath`; `discoveryApi.pickFolder(title)`; shadcn `Card`, `Button`, `Input`, `Switch`, `Badge`.
- Produces: `<FilesTab {profile} {expertMode} onUpdated={…} />` used by Task 6.

- [ ] **Step 1: Build the component** with four child-mode sections in order: **Can edit** (`allowWrite`), **Can't edit** (`denyWrite`, hint: wins over Can edit), **Hidden** (`denyRead`), **Visible even if hidden** (`allowRead`, rendered only when `denyRead` is non-empty, one-line hint). Rows: path (via `entryPath`) + remove button; sections: folder picker button reusing `pickFolder` with a per-section title. Copy style matches the current card ("Folders this app is allowed to modify…" tone; plain words, no jargon).
- [ ] **Step 2: Expert section** (rendered when `expertMode`): per-row "literal" switch converting `string ↔ { path, literal: true }`; "No filesystem protection" switch (`filesystem.disabled`) with warning line; "Allow .git/config writes" switch (`allowGitConfig`). All edits via `cloneProfile` + `persistProfile` with local `saving`/`saveError` like `PermissionsTab`.
- [ ] **Step 3: Verify** — `pnpm check` clean; `pnpm test` still green.
- [ ] **Step 4: Commit** — `git add src/lib/components/tabs/FilesTab.svelte && git commit -m "feat(ui): Files & folders tab with expert controls"`.

### Task 4: Network tab

**Files:**
- Create: `src/lib/components/tabs/NetworkTab.svelte`

**Interfaces:**
- Consumes: same props/helpers as Task 3; `parsePortList`; existing network logic from `PermissionsTab.svelte` (modes, `domainRuleError`, domain add/remove) — move it, don't reinvent.
- Produces: `<NetworkTab {profile} {expertMode} onUpdated={…} />`.

- [ ] **Step 1: Move** the Network card code (three modes, allowed/blocked domain lists + validation) into the component verbatim.
- [ ] **Step 2: Add collapsed "Specific ports" section** (child mode): two comma-separated inputs (`allowedPorts`, `deniedPorts`) via `parsePortList`; `null` → `saveError`; empty → delete the key (pattern used by credentials save).
- [ ] **Step 3: Expert section**: "Allow apps to listen on local ports" (`allowLocalBinding`), "Allow unauthenticated proxy" (`allowUnauthenticatedHttpProxy`, warning), "All unix sockets" (`allowAllUnixSockets`, warning about docker/dbus exposure) + `allowUnixSockets` path rows.
- [ ] **Step 4: Verify** — `pnpm check && pnpm test`.
- [ ] **Step 5: Commit** — `git commit -am "feat(ui): Network tab with ports and expert socket controls"`.

### Task 5: Hardware & Credentials tabs

**Files:**
- Create: `src/lib/components/tabs/HardwareTab.svelte`
- Create: `src/lib/components/tabs/CredentialsTab.svelte`

**Interfaces:**
- Consumes: `capabilitiesMeta` and credential logic from `PermissionsTab.svelte` — move verbatim; expert section adds `filesystem.allowDevices` rows.
- Produces: `<HardwareTab {profile} {expertMode} onUpdated={…} />`, `<CredentialsTab {profile} onUpdated={…} />` (no expert section).

- [ ] **Step 1: Move** the Hardware card (8 capability switches) and Credentials card (files, env vars, plaintext injection, mask/plaintext rule) into their components verbatim.
- [ ] **Step 2: Hardware expert section**: "Extra device paths" — text input + Add button for `allowDevices` rows (validate entry starts with `/dev/`), Linux-only hint line.
- [ ] **Step 3: Verify** — `pnpm check && pnpm test`.
- [ ] **Step 4: Commit** — `git commit -am "feat(ui): Hardware & Credentials tabs, expert device paths"`.

### Task 6: App wiring, expert switch, remove PermissionsTab

**Files:**
- Modify: `src/App.svelte`
- Modify: `src/lib/types/session.ts`
- Modify: `src/lib/components/tabs/OverviewTab.svelte`
- Modify: `src/lib/components/tabs/PromptsTab.svelte` (prop wiring only if label changes)
- Delete: `src/lib/components/tabs/PermissionsTab.svelte`

**Interfaces:**
- Consumes: all four tab components + `saveExpertMode` (Task 2).
- Produces: final tab set `overview | files | network | hardware | credentials | prompts | activity | launch`.

- [ ] **Step 1:** Update `AppTab` union and nav array to the eight tabs in order (Overview, Files & folders, Network, Hardware & devices, Credentials, Prompts, Activity, Launch); wrap the nav row in a flex container with the Expert switch (`Switch` + small "Expert" label) right-aligned, visible whenever a profile is selected; `onchange` → `saveExpertMode(profile, checked)` → `onUpdated`. Add `overflow-x-auto` to the nav for narrow windows.
- [ ] **Step 2:** Replace the `permissions` render branch with the four new tab branches; delete `PermissionsTab.svelte`.
- [ ] **Step 3:** Update `NavigatePayload.tab` union (`session.ts`) and `OverviewTab` prop type; Overview "Customize details…" → `files`; Prompts "Open Permissions" wiring → `files`.
- [ ] **Step 4: Verify** — `pnpm check && pnpm test` green; grep confirms no `PermissionsTab`/`'permissions'` tab references remain.
- [ ] **Step 5: Commit** — `git add -A && git commit -m "feat(app): four permission tabs with expert switch"`.

### Task 7: Docs

**Files:**
- Modify: `docs/profiles.md`
- Modify: `docs/architecture.md`

**Interfaces:** consumes final field names from Tasks 1–2.

- [ ] **Step 1:** `docs/profiles.md`: document `expertMode` (UI-only, default false), `allowGitConfig`, literal entry form, and the new tab list.
- [ ] **Step 2:** `docs/architecture.md`: update the "five tabs" sentence to the eight tabs.
- [ ] **Step 3: Commit** — `git commit -am "docs: permission tabs and expert mode"`.