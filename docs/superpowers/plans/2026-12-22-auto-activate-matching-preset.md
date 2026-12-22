# Auto-Activate Matching Preset Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** When a profile's edits make its sandbox config exactly equal another preset (built-in or custom), that preset becomes the active one; the "Save as custom preset" card hides itself and no diff is shown.

**Architecture:** A new pure matcher `matchingCustomPreset` in `preset-diff.ts` mirrors the existing `matchingPresetId`. One `$effect` in `OverviewTab.svelte` checks for an exact match after every profile change: built-in wins over custom; when the app is not running it applies immediately via the existing `applyPreset`/`applyCustom`; when running it shows the existing "Restart with X" confirm banner (user chose confirm-before-restart). The save card already hides itself when `changes` is empty, so no new UI.

**Tech Stack:** Svelte 5 runes, Vitest (unit), Playwright browser-mode e2e (mocked IPC).

**Spec:** `docs/superpowers/specs/2026-12-22-preset-modification-indication-design.md` (the indication feature this extends), plus the user's extension: exact match ⇒ that preset becomes active (custom presets included), save card hidden, no diff shown; running apps confirm the restart.

## Global Constraints

- Work on branch `feat/preset-modification-indication` (already based on `development`).
- Reuse existing apply commands (`apply_preset_to_profile`, `apply_custom_preset_to_profile`) — never re-implement preset application.
- TDD for the pure helper (Task 1); component effect is covered by e2e (Task 3).
- Gate before done: `pnpm check`, `pnpm test`, `pnpm test:e2e`, `pnpm test:catalog`; then `ponytail-review` on the diff.
- No Rust changes. No version bumps.

## Review Focus

1. User tweaks back onto the *active* preset (`customized: true`, config == active preset) → must clear `customized`, show Active, hide save card. Pinned by the E2E Revert fixture test (Task 3).
2. App is running and edits land on a match → show the confirm banner, never restart silently. Pinned by the banner e2e (Task 3).
3. Auto-apply must not loop: exactly one `apply_preset_to_profile` invoke for a match, not a retry storm on success or failure. Pinned by the invoke-count assertion in the E2E Match test (Task 3).
4. Built-in and custom presets both match → built-in wins (canonical). Structural: the effect's built-in branch returns before the custom check; both paths proven by E2E Match (built-in) and E2E Custom Match (custom) tests.
5. Auto-apply command rejects → error banner shows, no retry loop. The effect does not read `applying`/`applyError`, so a failure changes no tracked dependency and does not re-fire. Reviewed in ponytail-review (Task 4); no dedicated e2e (mock-rejection wiring not worth a fixture).

---

### Task 1: `matchingCustomPreset` helper

**Files:**
- Modify: `src/lib/preset-diff.ts`
- Test: `src/lib/preset-diff.test.ts`

**Interfaces:**
- Consumes: existing `diffSandbox`, types `CustomPreset`, `SandboxRuntimeConfig`, `InferenceServerEntry`.
- Produces: `matchingCustomPreset(presets: CustomPreset[], current: SandboxRuntimeConfig, inferenceEntries?: InferenceServerEntry[]): CustomPreset | null` — first preset (in list order) whose `config` matches `current` exactly (inference loopback rules normalized), else `null`. Caller passes the already scope-filtered list.

- [ ] **Step 1: Write the failing tests** in `preset-diff.test.ts` (follow the existing test style in that file):
  - returns the preset whose config equals the current config (exact match, extra preset listed first that does NOT match).
  - returns `null` when no config matches.
  - returns `null` for an empty list.
  - inference normalization: current config carries a loopback rule derived from an inference entry; preset config lacks it; passing `inferenceEntries` still matches.

- [ ] **Step 2: Run to verify RED** — `pnpm test src/lib/preset-diff.test.ts`, expect FAIL (function not exported).

- [ ] **Step 3: Implement** `matchingCustomPreset` in `preset-diff.ts` next to `matchingPresetId`: iterate, `diffSandbox(current, preset.config, inferenceEntries).size === 0` → return the preset.

- [ ] **Step 4: Run to verify GREEN** — same command, PASS; then `pnpm check` clean.

- [ ] **Step 5: Commit** — `git add src/lib/preset-diff.ts src/lib/preset-diff.test.ts && git commit -m "feat(diff): match custom presets exactly"`.

---

### Task 2: Auto-apply effect in OverviewTab

**Files:**
- Modify: `src/lib/components/tabs/OverviewTab.svelte`

**Interfaces:**
- Consumes: `matchingPresetId`, `matchingCustomPreset` (Task 1); existing `applyPreset`, `applyCustom`, `applicablePresets`, `category`, `presetBaselines`, `isRunning`, `pendingPreset`, `pendingCustom`.
- Produces: no new exports; internal `$effect` + two dismissal sets.

- [ ] **Step 1: Add dismissal state and effect** after the existing `selectedPresetId` derived:

```ts
let dismissedPresets = $state(new Set<string>());
let dismissedCustoms = $state(new Set<string>());
const matchedCustom = $derived(
  matchingCustomPreset(applicablePresets, profile.sandbox, profile.inferenceServers),
);
```

The effect (do NOT read `applying` or `applyError` inside it — a failed apply must not re-trigger it):

```ts
$effect(() => {
  if (pendingPreset || pendingCustom) return;
  const builtinId = matchingPresetId(category?.presets ?? [], presetBaselines, profile.sandbox, profile.inferenceServers);
  if (builtinId) {
    if (profile.presetId === builtinId && !profile.customized && !profile.customPresetId) return;
    if (dismissedPresets.has(builtinId)) return;
    const preset = category?.presets.find((p) => p.id === builtinId);
    if (!preset) return;
    if (isRunning) pendingPreset = preset;
    else void applyPreset(preset);
    return;
  }
  const custom = matchedCustom;
  if (!custom) return;
  if (profile.customPresetId === custom.id && !profile.customized) return;
  if (dismissedCustoms.has(custom.id)) return;
  if (isRunning) pendingCustom = custom;
  else void applyCustom(custom);
});
```

- [ ] **Step 2: Clear dismissals on profile switch** — in the existing `$effect` reset block (the `untrack(() => { ... })` on `profile.id`), add `dismissedPresets.clear(); dismissedCustoms.clear();`.

- [ ] **Step 3: Replace both "Keep Current" `onclick` handlers** (`pendingPreset = null` and `pendingCustom = null`) with a shared dismiss that records the decline so the effect stops nagging:

```ts
function dismissPending() {
  if (pendingPreset) dismissedPresets.add(pendingPreset.id);
  if (pendingCustom) dismissedCustoms.add(pendingCustom.id);
  pendingPreset = null;
  pendingCustom = null;
}
```

- [ ] **Step 4: Verify** — `pnpm check` clean, `pnpm test` green.

- [ ] **Step 5: Commit** — `git add src/lib/components/tabs/OverviewTab.svelte && git commit -m "feat(overview): auto-activate the exact-matching preset"`.

---

### Task 3: E2E coverage

**Files:**
- Modify: `e2e/fixtures.ts`, `e2e/ui.spec.ts`

**Interfaces:**
- Consumes: the effect from Task 2; existing mock keys and `getCapturedInvokes`/`emitMockEvent` helpers.
- Produces: three new fixture profiles + apply-command mocks + tests.

- [ ] **Step 1: Fixtures.** In `e2e/fixtures.ts`:
  - Change `mineConfig.network.allowedDomains` to `['example.com:443', 'example.org:443']` (differs from `safeBrowsing` only in domains; filesystem untouched). E2E Custom's diff vs `mine` stays `+ extra.com:443`, so existing assertions hold.
  - Add `matchProfile` (id `e2e-match`, name `E2E Match`, `presetId: 'safe-browsing'`, `customized: true`, sandbox = `offlineBrowsing` exactly) and `revertProfile` (id `e2e-revert`, name `E2E Revert`, `presetId: 'safe-browsing'`, `customized: true`, sandbox = `safeBrowsing` exactly) and `customMatchProfile` (id `e2e-custom-match`, name `E2E Custom Match`, `presetId: 'safe-browsing'`, `customized: true`, sandbox = `mineConfig` exactly).
  - `list_profiles: () => [E2E_BROWSER, E2E_CUSTOM, E2E_MATCH, E2E_CUSTOM_MATCH, E2E_REVERT]` — E2E Browser stays `list[0]` (auto-selected).
  - Add the three profiles to `ipcContext` (`E2E_MATCH`, `E2E_CUSTOM_MATCH`, `E2E_REVERT`).
  - Mocks: `apply_preset_to_profile: (args) => args?.id === 'e2e-match' ? { ...E2E_MATCH, presetId: 'offline-browsing', customized: false } : { ...E2E_REVERT, customized: false }` and `apply_custom_preset_to_profile: () => ({ ...E2E_CUSTOM_MATCH, customPresetId: 'mine', customized: false })`.

- [ ] **Step 2: Tests** in `e2e/ui.spec.ts`:
  - `exact match activates the built-in preset and hides the save card`: click `E2E Match` → `Offline Browsing` card button contains `Active`; `getByText(/Modified ·/)` count 0; `Save as custom preset` count 0; captured invokes contain `apply_preset_to_profile` exactly once (pins no-loop).
  - `exact match activates the custom preset`: click `E2E Custom Match` → the `Mine` card button contains `Active`; save card count 0; no `Modified ·` pill.
  - `tweaking back onto the active preset clears customization`: click `E2E Revert` → `Safe Browsing` card shows `Active`; save card count 0.
  - `running app asks before restarting into the matched preset`: `emitMockEvent(page, 'sandbox-it://sessions-changed', [{ ...session, profileId: 'e2e-match' }])` BEFORE clicking `E2E Match` → banner text `Restart with Offline Browsing` visible; captured invokes contain neither `apply_preset_to_profile` nor `restart_with_preset`.

- [ ] **Step 3: Run** — `pnpm test:e2e`, expect all tests pass (existing shell test unaffected: list[0] unchanged).

- [ ] **Step 4: Commit** — `git add e2e && git commit -m "test(e2e): auto-activate matching presets"`.

---

### Task 4: Docs + full gate + review

**Files:**
- Modify: `docs/architecture.md`

- [ ] **Step 1:** Extend the Overview-tab sentence in the Frontend section: the tab auto-activates the preset the profile matches exactly (built-in before custom); a running app confirms the restart via the existing banner.

- [ ] **Step 2:** Gate — `pnpm check`, `pnpm test`, `pnpm test:e2e`, `pnpm test:catalog`, all green. No Rust change → no `cargo test`.

- [ ] **Step 3:** `ponytail-review` on `git diff development..HEAD`; fix every finding automatically; commit docs + fixes.