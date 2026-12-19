# Custom Presets Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Let users save a customized sandbox config as a named custom preset (app-scoped or global), apply it from the wizard and Overview tab, promote/demote/delete it, and see per-field modifications with reset until saved.

**Architecture:** A Rust store of one JSON per preset in `~/.config/sandbox-it/presets/` mirrors the profiles store; profiles gain `customPresetId`; a pure TS diff helper compares `profile.sandbox` against the base config (built-in preset or custom preset) to drive modified-field badges and resets.

**Tech Stack:** Rust (Tauri v2 commands), Svelte 5 runes + TypeScript, Tailwind v4, vitest, cargo test. No new dependencies.

**Spec:** `docs/superpowers/specs/2026-12-19-custom-presets-design.md`

## Global Constraints

- Sandbox config maps 1:1 to `SandboxRuntimeConfig`; never re-implement OS sandboxing in this repo.
- Preset names are globally unique, enforced in Rust on save.
- Custom preset config is stored verbatim; creation from a custom preset skips `build_preset_sandbox` and catalog deltas.
- App identity is `appId` (discovery id); app-scoped presets apply only where `appId` matches.
- Inference-server picks (loopback rule rewrites) must never show as "modified".
- Existing `customized` flag keeps its current meaning; new UI is diff-based.
- Every edited `.svelte` file is validated with the Svelte MCP `svelte-autofixer` before commit.

## Review Focus

- Saving a duplicate preset name → Rust rejects with an error (Task 1 test).
- App-scoped preset applied to a non-matching app (wizard create, Overview apply) → rejected (Task 2 test).
- `customPresetId` pointing at a deleted preset → UI falls back to the built-in baseline, no crash (Task 3 test).
- ai-agent profile with inference servers selected → diff shows no modification (Task 3 test).
- Resetting the last changed field → `customized` recomputed to false so the sidebar dot clears (Task 4 test).

---

### Task 1: Custom preset store + management commands (Rust)

**Files:**
- Create: `src-tauri/src/profiles/custom_presets.rs`
- Modify: `src-tauri/src/profiles/mod.rs` (commands + module wiring)
- Modify: `src-tauri/src/profiles/schema.rs` (add `custom_preset_id` to `AppProfile`; fix struct literals in tests)
- Modify: `src-tauri/src/lib.rs` (register commands)
- Test: `src-tauri/src/profiles/custom_presets.rs` (`#[cfg(test)] mod tests`)

**Interfaces:**
- Consumes: `SandboxRuntimeConfig` (Deserialize), `slugify_profile_id`, `atomic_write_json` from existing modules.
- Produces:
  - `enum PresetScope { App, Global }` (serde camelCase `"app"|"global"`)
  - `struct CustomPreset { id: String, name: String, scope: PresetScope, app_id: Option<String>, config: SandboxRuntimeConfig }` (Serialize+Deserialize, camelCase)
  - `struct SaveCustomPresetInput { id: Option<String>, name: String, scope: PresetScope, app_id: Option<String>, config: SandboxRuntimeConfig }` (Deserialize, camelCase)
  - `struct CustomPresetStore` with `from_default_paths()`, `list()`, `save(input) -> Result<CustomPreset, String>`, `promote(id)`, `demote(id, app_id)`, `delete(id)`, `get(id)`
  - Tauri commands: `list_custom_presets`, `save_custom_preset`, `promote_custom_preset`, `demote_custom_preset`, `delete_custom_preset`, `get_preset_baseline(category, preset_id, app_type, working_dir) -> SandboxRuntimeConfig`
  - `AppProfile.custom_preset_id: Option<String>`

- [ ] **Step 1: Write failing tests** in `custom_presets.rs`: `save_rejects_duplicate_name`, `save_app_scope_requires_app_id`, `save_update_in_place_keeps_name`, `promote_clears_app_id`, `demote_sets_scope_and_app`, `delete_removes_file`, `baseline_matches_build_preset_sandbox` (compare `get_preset_baseline` output for `web-browser`/`safe-browsing` against `build_preset_sandbox` with same inputs).
- [ ] **Step 2:** `cargo test --manifest-path src-tauri/Cargo.toml` → FAIL (module missing).
- [ ] **Step 3:** Implement store in a `presets/` dir (`paths.rs` helper if present, else `~/.config/sandbox-it/presets`). `save`: validate name non-empty, scope=app requires non-empty `app_id`, global requires none; uniqueness across all presets excluding `input.id`; id = slug of name, collision-suffixed; write one JSON. `get_preset_baseline` delegates to `build_preset_sandbox`. Add `custom_preset_id` field with `#[serde(default)]` and fix every `AppProfile` literal (schema.rs tests, store.rs tests, tray.rs tests, sessions.rs:1201).
- [ ] **Step 4:** `cargo test` → PASS.
- [ ] **Step 5:** Register commands in `lib.rs`, commit: `feat: custom preset store and management commands`.

### Task 2: Create/apply/restart with custom presets (Rust)

**Files:**
- Modify: `src-tauri/src/profiles/store.rs` (`CreateProfileInput.custom_preset_id`, `apply_custom_preset`)
- Modify: `src-tauri/src/profiles/mod.rs` (`apply_custom_preset_to_profile` command)
- Modify: `src-tauri/src/sessions.rs` (`restart_with_custom_preset` command, mirror `restart_with_preset`)
- Modify: `src-tauri/src/lib.rs`
- Test: `src-tauri/src/profiles/store.rs` tests

**Interfaces:**
- Consumes: Task 1 `CustomPresetStore::get/list`, `PresetScope`.
- Produces: `ProfileStore::apply_custom_preset(id: &str, preset: &CustomPreset) -> Result<AppProfile, String>`; commands `apply_custom_preset_to_profile(id, preset_id)`, `restart_with_custom_preset(id, preset_id)`.

- [ ] **Step 1: Write failing tests**: `create_with_custom_preset_uses_preset_config` (sandbox equals preset config, `custom_preset_id` set, no catalog deltas applied), `create_rejects_app_scoped_preset_for_other_app`, `create_rejects_unknown_preset`, `apply_custom_preset_sets_sandbox_marker_and_customized` (also clears `prompts.always_allowed_*`).
- [ ] **Step 2:** `cargo test` → FAIL.
- [ ] **Step 3:** In `create_from_preset`: when `custom_preset_id` set, load + validate applicability (Global, or App with `app_id == input.app_id`), use `preset.config.clone()` as sandbox, skip `build_preset_sandbox` and deltas. `apply_custom_preset`: get profile, `sandbox = preset.config.clone()`, `custom_preset_id = Some(preset.id)`, `customized = true`, clear prompt always-allowed lists, save. `restart_with_custom_preset` mirrors `restart_with_preset` (stop if running → apply → emit → relaunch if was running).
- [ ] **Step 4:** `cargo test` → PASS.
- [ ] **Step 5:** Register commands, commit: `feat: create and apply custom presets`.

### Task 3: Frontend types, API wrapper, diff helper

**Files:**
- Modify: `src/lib/types/profile.ts` (`CustomPresetScope`, `CustomPreset`, `SaveCustomPresetInput`, `CreateProfileInput.customPresetId?`)
- Create: `src/lib/api/custom-presets.ts` (`customPresetsApi.list/save/promote/demote/remove`; add `profilesApi.presetBaseline/applyCustomPreset`, `sessionsApi.restartWithCustomPreset`)
- Create: `src/lib/preset-diff.ts` + `src/lib/preset-diff.test.ts`
- Modify: `src/lib/components/tabs/profile-edit.ts` + `profile-edit.test.ts`

**Interfaces:**
- Produces (preset-diff.ts):
  - `export type SandboxFieldKey = 'cap.display' | 'cap.gpu' | 'cap.audioPlayback' | 'cap.audioCapture' | 'cap.videoCapture' | 'cap.desktopPortals' | 'cap.clipboard' | 'cap.pty' | 'net.disabled' | 'net.allowed' | 'net.denied' | 'net.allowedPorts' | 'net.deniedPorts' | 'net.allowLocalBinding' | 'net.allowAllUnixSockets' | 'net.allowUnixSockets' | 'net.allowUnauthenticatedHttpProxy' | 'fs.disabled' | 'fs.denyRead' | 'fs.allowRead' | 'fs.allowWrite' | 'fs.denyWrite' | 'fs.allowGitConfig' | 'fs.allowDevices' | 'cred.files' | 'cred.envVars' | 'cred.allowPlaintextInject'`
  - `diffSandbox(current, baseline, inferenceEntries?): Set<SandboxFieldKey>` — deep-compares each key; for ai-agent normalizes `net.allowed` by dropping loopback rules and rules derivable from `inferenceEntries` on both sides
  - `resetField(profile: AppProfile, key: SandboxFieldKey, baseline: SandboxRuntimeConfig): void` — mutates `profile.sandbox` to the baseline value for that key
  - `baselineFor(profile, presets: CustomPreset[], builtinBaseline: SandboxRuntimeConfig): SandboxRuntimeConfig` — custom preset config when `customPresetId` matches, else builtin (dangling id → builtin)
  - `persistProfile(mutated, customizedOverride?: boolean)` — override sets `customized`, default stays `true`

- [ ] **Step 1: Write failing vitest tests** in `preset-diff.test.ts`: `flags_only_changed_fields` (toggle one capability, add one domain → exactly those keys), `inference_picks_are_not_modified` (ai-agent baseline loopback trio vs profile with Ollama entry → empty set), `baseline_for_falls_back_when_preset_missing`, `reset_field_restores_baseline_value`. In `profile-edit.test.ts`: `persistProfile_override_clears_customized`.
- [ ] **Step 2:** `pnpm test` → FAIL.
- [ ] **Step 3:** Implement helper (pure TS; reuse `inferenceRules` from `$lib/inference`), API wrapper, types.
- [ ] **Step 4:** `pnpm test` → PASS.
- [ ] **Step 5:** Commit: `feat: custom preset types, API and diff helper`.

### Task 4: Modified-field badges + per-field reset in tabs

**Files:**
- Modify: `src/App.svelte` (compute `baseline` = `baselineFor(profile, customPresets, builtinBaseline)`; fetch builtin via `profilesApi.presetBaseline(...)` and list via `customPresetsApi.list()`; pass `baseline` to the four tabs and OverviewTab)
- Modify: `src/lib/components/tabs/HardwareTab.svelte`, `FilesTab.svelte`, `NetworkTab.svelte`, `CredentialsTab.svelte`
- Test: covered by Task 3 tests; UI verified by `pnpm check` + autofixer

**Interfaces:**
- Consumes: Task 3 `diffSandbox`, `resetField`, `baseline` prop.
- Produces: tabs accept `baseline: SandboxRuntimeConfig` prop; each editable row whose `diffSandbox` key is set shows an amber "Modified" badge and a reset button calling `resetField` then `persistProfile(mutated)` — on reset also pass `customizedOverride = diffSandbox(afterReset).size > 0`.

- [ ] **Step 1:** Add `baseline` prop + diff computation to the four tabs; badge + reset button per changed field following each tab's existing row layout and Tailwind idioms (amber badge like the existing warnings).
- [ ] **Step 2:** App.svelte: baseline state per selected profile (recompute on profile change), pass down.
- [ ] **Step 3:** `pnpm check` → 0 errors; `pnpm test` → PASS.
- [ ] **Step 4:** Svelte MCP `svelte-autofixer` on each edited `.svelte` file → no issues.
- [ ] **Step 5:** Commit: `feat: modified-field indication and per-field reset`.

### Task 5: Overview tab — save, apply, manage custom presets

**Files:**
- Modify: `src/lib/components/tabs/OverviewTab.svelte`
- Test: `pnpm check` + autofixer (no component test infra)

**Interfaces:**
- Consumes: Task 3 API + types; `baseline`; diff set for the save offer.
- Produces: OverviewTab props gain `customPresets: CustomPreset[]`, `onCustomPresetsChanged: () => void`.

- [ ] **Step 1:** "Save as preset" card shown when `diffSandbox(profile.sandbox, baseline).size > 0`: name Input + scope select ("This app" / "Global") + Save; when `profile.customPresetId` exists and matches a listed preset, offer "Update <name>" (save with `id`). Show errors inline like `applyError`.
- [ ] **Step 2:** "Custom presets" card: applicable presets (`scope === 'global' || appId === profile.appId`) as selectable rows with the existing pendingPreset confirm flow (running → `restartWithCustomPreset`, stopped → `applyCustomPreset`); "Based on: <name>" badge when `customPresetId` set. Management rows for all presets: scope badge, Promote (global), Demote → app picker from `discoveryApi.listInstalledApps()`, Delete (confirm).
- [ ] **Step 3:** `pnpm check` → 0 errors; `pnpm test` → PASS; autofixer → no issues.
- [ ] **Step 4:** Commit: `feat: custom preset save/apply/manage in Overview tab`.

### Task 6: Wizard Protection step — custom presets section

**Files:**
- Modify: `src/lib/components/wizard/AddAppWizard.svelte`
- Test: `pnpm check` + autofixer

**Interfaces:**
- Consumes: Task 3 `customPresetsApi.list`, `CustomPreset`; `CreateProfileInput.customPresetId`.
- Produces: wizard state `customPresetId`; Protection step renders a "Custom presets" section (global + app-scoped matching `catalogHit?.id ?? selectedDesktopId`); selecting one clears `selectedPresetId` (mutually exclusive); `createProfile` passes `customPresetId`.

- [ ] **Step 1:** Load presets on mount; add section under the built-in preset list; selection state + mutual exclusion; pass `customPresetId` in `createFromPreset` input.
- [ ] **Step 2:** `pnpm check` → 0 errors; `pnpm test` → PASS; autofixer → no issues.
- [ ] **Step 3:** Commit: `feat: custom presets in wizard protection step`.

### Task 7: Docs + full verification

**Files:**
- Modify: `docs/profiles.md` (custom presets section: store path, schema, scope rules)
- Modify: `docs/architecture.md` (data-layout row for `presets/`, command additions)

- [ ] **Step 1:** Update both docs to match the shipped behavior.
- [ ] **Step 2:** `cargo test` + `pnpm test` + `pnpm check` all green.
- [ ] **Step 3:** Commit: `docs: custom presets documentation`.