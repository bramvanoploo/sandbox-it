# Custom Presets — Design

Date: 2026-12-19 · Status: approved by human partner (chat, 2026-12-19)

## Intent & why

Users tune a profile past its built-in preset ("Files", "Network", "Hardware", "Credentials"
tabs). Today that tuning is a dead end: it lives only in the profile, marked `customized`, and
switching presets discards it. Custom presets make the tuned sandbox config reusable:

- Save the current sandbox config as a named preset (unique name), scoped **to one app** or
  **global** (usable for any app).
- Pick custom presets from the wizard's Protection step and the Overview tab, replacing the
  built-in preset choice (same replace-permissions confirmation; running sessions restart).
- Promote app→global, demote global→app (pick the app), delete.
- Until saved, show which fields differ from the base preset and let the user reset each field
  back to the base value. Once saved, the preset's stored config *is* the defaults for that base.

## Goals

1. Custom preset store: one JSON per preset in `~/.config/sandbox-it/presets/<id>.json` with
   `id`, `name`, `scope` (`app` | `global`), `appId` (app scope only), `config`
   (`SandboxRuntimeConfig`). Names globally unique, enforced in Rust.
2. Save flow (Overview tab, diff-based): when the profile's sandbox differs from its base config,
   offer "Save as preset" — name + scope choice. If the profile is already based on a custom
   preset, offer updating that preset in place (same name/scope).
3. Apply flow: wizard Protection step gets a separate "Custom presets" section (global + app-scoped
   presets matching the selected app's `appId`); selecting one replaces the built-in preset choice
   and creation uses the preset config. Overview tab gets a "Custom presets" card: applicable
   presets with Apply (confirm + restart when running), plus management rows (scope badge,
   promote, demote with app picker from discovery, delete).
4. Per-field modification indication: Files/Network/Hardware/Credentials tabs mark fields that
   differ from the base config and offer a per-field reset restoring the base value.
5. `AppProfile` gains optional `customPresetId`; the UI shows "Based on: <name>". The existing
   `customized` flag keeps its current meaning (sidebar dot, preset-switch warning).
6. Inference-server picks must not show as "modified": the diff normalizes loopback rules
   (frontend already has helpers in `src/lib/inference.ts`).

## Non-goals / anti-goals

- No protection levels for custom presets (they display "Custom"); deriving strict/balanced/open
  from an arbitrary config would be fake precision.
- No renaming, no preset-manager page, no per-list-item reset (reset restores the whole field's
  base value).
- No modification indication for Prompts or Launch edits — not part of preset permissions.
- No diff of runtime config vs stored config (diff target is `profile.sandbox` vs base).
- No Windows work (project targets Linux/WSL/macOS).

## Constraints

- Sandbox policy maps 1:1 to the runtime `SandboxRuntimeConfig`; every stored config passes the
  existing strict validation (`profiles/schema.rs`, runtime Zod schema on resolve).
- App identity is `appId` (discovery id); profiles carry `appId`, wizard sets it from
  `catalogHit?.id ?? selectedDesktopId`.
- `build_preset_sandbox(category, presetId, appType, workingDir)` is the single source for
  built-in baseline config; custom presets store their config verbatim.
- No new dependencies. New Tauri commands register in `lib.rs`.

## Approaches considered

1. **Snapshot store, one JSON per preset under `~/.config/sandbox-it/presets/` (chosen).**
   Mirrors the profiles store; scope is one field; listing/filtering is trivial; validation reuses
   existing schema code.
2. Prefix files inside `profiles/` — rejected: mixes namespaces, listing and cleanup awkward.
3. Presets inside `settings.json` — rejected: unbounded growth in one file, heavier validation.
4. Frontend-only presets — rejected: must survive app restarts and be enforced identically to
   built-ins; Rust store is the right home.

## Design decisions (approved)

- Preset captures **sandbox config only** (capabilities, network, filesystem, credentials).
- Baseline for indication/reset: built-in preset config normally; the custom preset's config when
  the profile has `customPresetId`. Reset always restores "my chosen base".
- Save offer is diff-based (sandbox differs from base), not the coarse `customized` flag.
- `createFromPreset` input gains optional `customPresetId`; store validates applicability
  (global, or app scope with matching `appId`) and uses the preset config instead of
  `build_preset_sandbox`. One create path, no second command.
- Apply to existing profile: new store method + two commands mirroring the built-in pair
  (`apply_custom_preset_to_profile`, `restart_with_custom_preset`).
- Manage commands: `list_custom_presets`, `save_custom_preset` (create or update-in-place by id),
  `promote_custom_preset`, `demote_custom_preset` (takes appId), `delete_custom_preset`.
- Demote app picker lists discovered apps (`discoveryApi.listInstalledApps()`), same source as
  wizard step 1.

## Builder calls (settle without asking)

- Diff helper lives in `src/lib/preset-diff.ts` (pure TS, unit-tested): compares sandbox fields
  against a baseline, normalizes ai-agent loopback/inference rules, exposes per-field changed set
  and a reset-field operation.
- Baseline reaches tabs via a prop computed in `App.svelte` (one `get_preset_baseline` invoke per
  profile load, plus the custom preset config when `customPresetId` is set); tabs stay presentational.
- After a per-field reset, `customized` is recomputed as "sandbox still differs from base"
  (persistProfile gains an optional override) so the sidebar dot clears when the last change is reset.
- Reset/apply on a running session: reuse the restart path; apply while stopped just saves.
- Custom preset id = slugified name (reuse `slugify_profile_id`), collision-suffixed like profiles.

## Tests

- `preset-diff.ts`: vitest — field-level changes, loopback normalization, reset restores base.
- Rust store tests: name uniqueness, update-in-place, scope validation on create/apply (app-scoped
  preset rejected for non-matching appId), promote/demote/delete.
- `svelte-check` + existing suite stay green.

## Docs

- `docs/profiles.md`: custom presets section (store path, schema, scope rules).
- `docs/architecture.md`: data-layout row for `presets/`, command list addition.