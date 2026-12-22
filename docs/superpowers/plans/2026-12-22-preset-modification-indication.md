# Preset Modification Indication Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** The Overview tab keeps the selected preset entry selected after the profile is tuned, marks it as modified, and lists every change vs that preset in the "Save as custom preset" card.

**Architecture:** Pure diff helpers in `src/lib/preset-diff.ts` (describe changes, find the preset the config matches exactly). `App.svelte` loads every preset config of the selected category into a record and passes it to `OverviewTab`, which renders the selection, the amber "Modified · N" pill, and the grouped change list. No Rust change, no persistence.

**Tech Stack:** Svelte 5 runes, TypeScript, Tailwind v4, vitest, Playwright (browser-mode e2e with mocked IPC).

**Spec:** `docs/superpowers/specs/2026-12-22-preset-modification-indication-design.md`

## Global Constraints

- No new dependencies; no Rust/schema changes.
- `diffSandbox` stays the single source for "what changed" (inference loopback normalization included).
- Labels reuse the wording of the Files/Network/Hardware/Credentials tabs.
- Display only: `presetId`, `customized`, `customPresetId` are never rewritten by this feature.

## Review Focus

- Profile with a custom preset applied and no built-in match → no built-in entry highlighted, save card still lists changes vs the custom preset. (Task 4 step 2)
- Inference server picks must not appear as changes. (Task 1 step 1)
- A profile whose tweaks equal another preset exactly → that preset is the selected entry, no Modified pill. (Task 1 step 1, Task 3 step 1)
- Long lists/paths → detail capped at 3 entries plus "+N more", values truncated. (Task 1 step 1)
- Baseline not yet loaded (first paint) → no pill, no empty card. (Task 2 step 3)

---

### Task 1: Diff description helpers

**Files:**
- Modify: `src/lib/preset-diff.ts`
- Test: `src/lib/preset-diff.test.ts`

**Interfaces:**
- Consumes: existing `diffSandbox(current, baseline, inferenceEntries?): Set<SandboxFieldKey>`, `entryPath` from `$lib/utils`.
- Produces:
  - `export interface ChangeDescription { area: 'files' | 'network' | 'hardware' | 'credentials'; label: string; detail: string }`
  - `export function describeChanges(current: SandboxRuntimeConfig, baseline: SandboxRuntimeConfig, inferenceEntries?: InferenceServerEntry[]): ChangeDescription[]`
  - `export function matchingPresetId(presets: PresetDefinition[], configs: Record<string, SandboxRuntimeConfig>, current: SandboxRuntimeConfig, inferenceEntries?: InferenceServerEntry[]): string | null`

- [ ] **Step 1: Write the failing tests** in `preset-diff.test.ts`

```ts
it('describes toggle and list changes with values', () => {
  const baseline = baseSandbox();
  const current = JSON.parse(JSON.stringify(baseline)) as SandboxRuntimeConfig;
  current.capabilities!.gpu = true;
  current.network.allowedDomains.push('other.com:443');
  const changes = describeChanges(current, baseline);
  expect(changes).toContainEqual({ area: 'hardware', label: 'GPU Acceleration', detail: 'off → on' });
  expect(changes).toContainEqual({ area: 'network', label: 'Allowed websites', detail: '+ other.com:443' });
});

it('inference picks are not described', () => {
  const ollama = { serverId: 'ollama', host: '127.0.0.1', port: 11434 };
  const baseline = baseSandbox();
  baseline.network.allowedDomains = ['localhost:8080', '127.0.0.1:8080', '[::1]:8080'];
  const current = JSON.parse(JSON.stringify(baseline)) as SandboxRuntimeConfig;
  current.network.allowedDomains = inferenceRules(ollama);
  expect(describeChanges(current, baseline, [ollama])).toEqual([]);
});

it('caps list details at three entries', () => {
  const baseline = baseSandbox();
  const current = JSON.parse(JSON.stringify(baseline)) as SandboxRuntimeConfig;
  current.network.allowedDomains = ['a.com:443', 'b.com:443', 'c.com:443', 'd.com:443', 'e.com:443'];
  const [only] = describeChanges(current, baseline).filter((c) => c.label === 'Allowed websites');
  expect(only.detail).toBe('+ a.com:443, + b.com:443, + c.com:443 +2 more');
});

it('matchingPresetId returns the preset the config equals exactly', () => {
  const a = baseSandbox();
  const b = JSON.parse(JSON.stringify(a)) as SandboxRuntimeConfig;
  b.network.allowedDomains = ['example.com:443', 'extra.com:443'];
  const presets = [{ id: 'a', label: 'A', summary: '', protectionLevel: 'strict', recommended: false },
                   { id: 'b', label: 'B', summary: '', protectionLevel: 'balanced', recommended: false }];
  expect(matchingPresetId(presets, { a, b }, b)).toBe('b');
  expect(matchingPresetId(presets, { a, b }, a)).toBe('a');
});
```

- [ ] **Step 2: Run `pnpm vitest run src/lib/preset-diff.test.ts`** — Expected: FAIL, `describeChanges` is not exported.
- [ ] **Step 3: Implement in `preset-diff.ts`**

`describeChanges` runs `diffSandbox` and maps each changed key through a table of `{ area, label, kind }`. Boolean kinds render `` `${on(base)} → ${on(current)}` `` with `on` = `off`/`on`; `net.disabled` uses label `Open internet` with the value as-is, `fs.disabled` uses label `Filesystem protection` with the value inverted. List kinds render `+x, −y` from the two lists (fs entries via `entryPath`, inference-normalized for `net.allowed`), capped at 3 entries then `+N more`, each value truncated at 40 characters. Labels: caps and macOS flags → `hardware`; `net.*` → `network`; `fs.*` → `files`; `cred.*` → `credentials`. Reuse the tab wording (`GPU Acceleration`, `Can edit`, `Allowed websites`, `Blocked websites`, `Hidden`, `Visible even if hidden`, `Device paths`, `Credential files`, `Environment variables`, `Plaintext injection`, `Allow apps to listen on local ports`, `All unix sockets`, `Specific unix sockets`, `Mach / XPC services`, `Allow unauthenticated proxy`, `Allow .git/config writes`, `Desktop Portals & File Pickers`, `Terminal (PTY)`, `Browser / Electron process support`, `Apple Events & open links`, `System TLS / configd lookup`, `Cross-sandbox process signals`).

`matchingPresetId` returns the first preset id whose config diffs empty against `current`.

- [ ] **Step 4: Run `pnpm vitest run src/lib/preset-diff.test.ts`** — Expected: PASS.
- [ ] **Step 5: Commit** — `git add src/lib/preset-diff.ts src/lib/preset-diff.test.ts && git commit -m "feat(diff): describe preset changes and match presets exactly"`

---

### Task 2: Load every preset config of the category

**Files:**
- Modify: `src/App.svelte`

**Interfaces:**
- Consumes: `profilesApi.presetBaseline(category, presetId, appType, workingDir)`.
- Produces: state `presetBaselines: Record<string, SandboxRuntimeConfig>` passed to `OverviewTab` as prop `presetBaselines`.

- [ ] **Step 1: Replace `builtinBaseline` with the record**

`let presetBaselines = $state<Record<string, SandboxRuntimeConfig>>({});` and in the existing selection `$effect`, fetch `Promise.all` over the category's preset ids (fallback: just `profile.presetId` when the category is unknown), storing `id → config`; clear the record before the fetch and honour the existing `cancelled` flag.

- [ ] **Step 2: Derive the baseline from the record**

`sandboxBaseline = baselineFor(selectedProfile, customPresets, presetBaselines[selectedProfile.presetId] ?? selectedProfile.sandbox)` — same semantics as today (`baselineFor` still prefers the custom preset config).

- [ ] **Step 3: Verify** — `pnpm check` passes; opening a profile still shows the same per-tab Modified markers (baseline resolves once, as before).
- [ ] **Step 4: Commit** — `git add src/App.svelte && git commit -m "feat(app): load all category preset baselines"`

---

### Task 3: Selection, pill, and change list in OverviewTab

**Files:**
- Modify: `src/lib/components/tabs/OverviewTab.svelte`

**Interfaces:**
- Consumes: `describeChanges`, `matchingPresetId` (Task 1), prop `presetBaselines` (Task 2).
- Produces: no new exports; the card markup is the deliverable.

- [ ] **Step 1: Compute the selected entry**

```ts
const selectedPresetId = $derived(
  matchingPresetId(category?.presets ?? [], presetBaselines, profile.sandbox, profile.inferenceServers) ??
    (profile.customPresetId ? null : profile.presetId),
);
const changes = $derived(describeChanges(profile.sandbox, baseline, profile.inferenceServers));
```

Replace `isActive` with `isPrimary = selectedPresetId === preset.id`. Clean config keeps the `Active` badge; a primary entry with `changed.size > 0` gets the amber pill `Modified · {changed.size}` (same classes as `ModifiedField`'s label, no reset button).

- [ ] **Step 2: Render the change list in the save card**

Above the name/scope row, group `changes` by `area` in the order files, network, hardware, credentials; each area with entries gets a muted header and rows of `label` + right-aligned monospace `detail`. The card still renders only when `changed.size > 0`.

- [ ] **Step 3: Verify** — `pnpm check` passes; with a custom preset applied and no exact match, no built-in entry is highlighted.
- [ ] **Step 4: Commit** — `git add src/lib/components/tabs/OverviewTab.svelte && git commit -m "feat(overview): mark modified preset and list its changes"`

---

### Task 4: E2E coverage

**Files:**
- Modify: `e2e/fixtures.ts`, `e2e/ui.spec.ts`

**Interfaces:**
- Consumes: mocked `list_categories` (now with presets) and `get_preset_baseline` (now per-preset-id configs).

- [ ] **Step 1: Fixtures** — give the mocked category two presets (`standard`, `strict`); make `get_preset_baseline` return a config per `presetId` arg; set the fixture profile to `customized: true` with a sandbox that differs from `standard` (one extra allowed domain, one extra writable folder). Add a second profile `E2E Custom` (`customized: true`, `customPresetId: 'mine'`) and a `list_custom_presets` mock returning one global preset `mine` whose config differs from that profile's sandbox by one allowed domain.
- [ ] **Step 2: Assertions** in `ui.spec.ts` — for `E2E Browser`: the `standard` entry shows `Modified · 2`, and the save card lists `Allowed websites` with `+ example.com:443` and `Can edit` with the extra folder. For `E2E Custom`: no built-in entry carries the Modified pill, and the save card lists the one changed allowed domain.
- [ ] **Step 3: Run `pnpm test:e2e`** — Expected: PASS (existing shell/launch/activity assertions unaffected).
- [ ] **Step 4: Commit** — `git add e2e && git commit -m "test(e2e): preset modification indication"`

---

### Task 5: Docs and completion gate

**Files:**
- Modify: `docs/architecture.md`

- [ ] **Step 1: One sentence** in the Frontend section: the Overview tab keeps the selected preset highlighted, marks it modified, and lists the changes vs it.
- [ ] **Step 2: Gate** — `pnpm check`, `pnpm test`, `pnpm test:e2e`, `pnpm test:catalog` green; `cargo test` in `src-tauri` only if Rust changed (it does not).
- [ ] **Step 3: Review** — run the `ponytail-review` skill on the branch diff and fix every finding.
- [ ] **Step 4: Commit** — `git add docs/architecture.md && git commit -m "docs: preset modification indication"`