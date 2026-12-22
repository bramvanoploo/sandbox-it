# Crash Prevention Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Stop users from toggling a profile's sandbox into a state that crashes, fails to start, or renders nothing for the app — automatically for every catalogued app.

**Architecture:** One pure rules module (`src/lib/app-compat.ts`) derives hard-breakage locks and degradation warnings from `appType`, and own-file protection from the binary path + a new declared `own_data_dirs` field. The field rides the existing catalog-delta flow (TOML → `payload_json.defaults` → merged at profile creation). Tabs consume the module to disable/warn; the Overview tab surfaces already-broken profiles.

**Tech Stack:** Svelte 5 + TypeScript + Tailwind (frontend), Rust + serde (backend), Bun + Zod (catalog build), Vitest (frontend), `cargo test` (Rust), Playwright (e2e).

**Spec:** `docs/superpowers/specs/2026-12-22-crash-prevention-design.md`

## Global Constraints

- Hard locks only for `gui`+`display` and `tui`/`cli`+`pty`; everything else advisory.
- `own_data_dirs` is seeded into `allowWrite` (writable) **and** protected from `denyRead`/`denyWrite`; the binary dir is read-protected only.
- Own-file containment is conservative: never falsely block; mid-string globs are not proven (allowed).
- Additive-only catalog deltas; blank entries and wildcard domains already rejected at build time.
- Gates before "done": `pnpm check`, `pnpm test`, `pnpm test:catalog`, `cargo test` (src-tauri), `pnpm test:e2e`, `pnpm test:e2e:gui` (display available), then `ponytail-review` the diff.
- Do not bump versions or tag.

## Review Focus

- A `gui` profile whose `display` is already off must show the "breaks this app" warning, not a locked switch (lock only applies while on). → pinned in Task 3.
- A bare command name (no `/`, resolved via PATH) has no derivable binary dir; own-file guard must not crash or block on it. → pinned in Task 2.
- Deny entry `~` (home root) must be recognized as covering `~/.config/App`; a mid-string glob must not falsely block. → pinned in Task 2.
- `own_data_dirs` on a custom-preset profile: seeding is skipped (custom preset replaces config) — protection still applies to declared dirs. → pinned in Task 1.
- Old profiles without `own_data_dirs` parse with the default (empty) and get capability rules only. → pinned in Task 1.

---

### Task 1: `own_data_dirs` through catalog → Rust → TS → wizard

**Files:**
- Modify: `scripts/build-catalog.ts` (defaultsSchema + applyDeltas + compileRows default)
- Modify: `src-tauri/src/catalog.rs` (`CatalogPayloadDefaults`, `CatalogDefaults`, mapping)
- Modify: `src-tauri/src/profiles/schema.rs` (`AppProfile.own_data_dirs`)
- Modify: `src-tauri/src/profiles/store.rs` (`CreateProfileInput.own_data_dirs` + seed merge)
- Modify: `src/lib/types/catalog.ts` (`CatalogDefaults.ownDataDirs`)
- Modify: `src/lib/types/profile.ts` (`AppProfile.ownDataDirs`, `CreateProfileInput.ownDataDirs`)
- Modify: `src/lib/components/wizard/AddAppWizard.svelte` (pass `ownDataDirs`)
- Test: `scripts/build-catalog.test.ts`, `src-tauri/src/catalog.rs` (inline tests), `src-tauri/src/profiles/store.rs` (inline tests)

**Interfaces:**
- Consumes: existing catalog-delta flow (`extra_allow_write` etc.).
- Produces: `AppProfile.ownDataDirs?: string[]` (camelCase on the JS boundary, `own_data_dirs` snake_case in TOML/payload); `CreateProfileInput.ownDataDirs`; catalog lookup returns `defaults.ownDataDirs`.

- [ ] **Step 1: Write failing catalog-build tests** in `scripts/build-catalog.test.ts`:
  - `defaultsSchema` accepts `own_data_dirs: ['~/.config/App']` and rejects unknown keys (existing strict test still passes).
  - `resolveEntryConfigs` merges `own_data_dirs` into `cfg.filesystem.allowWrite` (assert the resolved config's `allowWrite` contains it).
  Run: `pnpm test:catalog` → new tests FAIL (field unknown to schema).

- [ ] **Step 2: Add `own_data_dirs` to `defaultsSchema`** (`z.array(z.string().min(1)).default([])`) and push it into `cfg.filesystem.allowWrite` in `applyDeltas` (via existing `pushUnique`). Add `own_data_dirs: []` to the `compileRows` fallback defaults object. Run `pnpm test:catalog` → PASS.

- [ ] **Step 3: Write failing Rust catalog test** in `src-tauri/src/catalog.rs` tests: insert an app payload with `"defaults": { ..., "own_data_dirs": ["~/.config/Firefox"] }`, look it up, assert `hit.defaults.own_data_dirs` contains it. Run `cargo test -p sandbox-it catalog` (from `src-tauri`) → FAIL (field missing).

- [ ] **Step 4: Add `own_data_dirs: Vec<String>`** to `CatalogPayloadDefaults` (`#[serde(default)]`) and `CatalogDefaults`, and map it in `find_by_matcher`. Run the catalog test → PASS.

- [ ] **Step 5: Write failing store merge test** in `store.rs` tests: create a profile with `own_data_dirs: vec!["~/.config/App"]`, assert the stored `sandbox.filesystem.allow_write` contains it and `profile.own_data_dirs` equals the input. Also assert a custom-preset create does NOT seed it. Run `cargo test` → FAIL.

- [ ] **Step 6: Add the field to the structs and seed it:**
  - `schema.rs` `AppProfile`: `#[serde(default, skip_serializing_if = "Vec::is_empty")] pub own_data_dirs: Vec<String>`.
  - `store.rs` `CreateProfileInput`: `#[serde(default)] pub own_data_dirs: Vec<String>`.
  - In the `None =>` (non-custom-preset) branch, after the `extra_allow_write` loop, seed `own_data_dirs` into `sandbox.filesystem.allow_write` (trim, skip blank, dedupe via `entry_path`) and set `profile.own_data_dirs` to the trimmed input. Run store tests → PASS.

- [ ] **Step 7: TS types + wizard.** Add `ownDataDirs?: string[]` to `AppProfile` and `CreateProfileInput` (`types/profile.ts`) and `ownDataDirs: string[]` to `CatalogDefaults` (`types/catalog.ts`). In `AddAppWizard.svelte` `createProfile`, pass `ownDataDirs: catalogHit?.defaults.ownDataDirs`. Run `pnpm check` → PASS (types line up).

- [ ] **Step 8: Commit** — `feat(compat): own_data_dirs catalog field seeded into allowWrite`.

---

### Task 2: `app-compat.ts` rules module

**Files:**
- Create: `src/lib/app-compat.ts`
- Test: `src/lib/app-compat.test.ts`

**Interfaces:**
- Consumes: `AppProfile`, `CapabilitiesConfig`, `FilesystemPathEntry` from `$lib/types/profile`; `entryPath` from `$lib/utils`.
- Produces (exact signatures later tasks rely on):
  - `requiredCapabilities(profile: AppProfile): Array<{ key: keyof CapabilitiesConfig; reason: string }>`
  - `degradedCapabilities(profile: AppProfile): Array<{ key: keyof CapabilitiesConfig; note: string }>`
  - `protectedOwnPaths(profile: AppProfile): string[]`
  - `ownFileConflict(profile: AppProfile, field: 'denyRead' | 'denyWrite', entry: FilesystemPathEntry): string | null`

- [ ] **Step 1: Write failing tests** in `app-compat.test.ts` (Vitest, mirror `preset-diff.test.ts` fixtures):
  - `requiredCapabilities`: gui → `[{key:'display', reason:…}]`; tui → `[{key:'pty',…}]`; cli → `[{key:'pty',…}]`.
  - `degradedCapabilities`: only keys currently `false` among gpu/audioPlayback/audioCapture/clipboard; a profile with all on → `[]`.
  - `protectedOwnPaths`: `target.command: '/usr/bin/foo'` → includes `/usr/bin`; `/Applications/Foo.app/Contents/MacOS/Foo` → `/Applications/Foo.app`; bare `foo` → no binary dir (only ownDataDirs); `ownDataDirs` included.
  - `ownFileConflict`: denyRead `~` covers `~/.config/App` → non-null; denyRead `/usr` covers `/usr/bin/foo` → non-null; denyWrite `~/.config` covers own dir → non-null; denyRead of an unrelated path → null; mid-string glob `~/.config/*` → null (not proven).
  Run: `pnpm test` → FAIL (module missing).

- [ ] **Step 2: Implement the module.**
  - `requiredCapabilities`: `gui` → display; `tui`/`cli` → pty. Reason strings per the spec ("A GUI app can't render without a display." / "Nothing to run it in without a terminal.").
  - `degradedCapabilities`: map gpu→"runs without hardware rendering", audioPlayback→"no sound", audioCapture→"no microphone", clipboard→"no copy/paste"; filter to keys currently false.
  - `protectedOwnPaths`: derive binary dir (`lastIndexOf('.app/')` → bundle root, else `dirname` if command contains `/`, else none) + `ownDataDirs`; normalize (trim, strip trailing `/`).
  - `ownFileConflict`: normalize entry via `entryPath` (strip trailing `/`, strip a trailing `/*`); `covers(deny, own)` = `deny === '/' ? own.startsWith('/') : own === deny || own.startsWith(deny + '/')`; denyRead checks binary dir + own dirs, denyWrite checks own dirs only; return the matching reason string, else `null`.
  Run: `pnpm test` → PASS.

- [ ] **Step 3: Commit** — `feat(compat): appType capability rules + own-file containment`.

---

### Task 3: HardwareTab capability locks + warnings

**Files:**
- Modify: `src/lib/components/tabs/HardwareTab.svelte`

**Interfaces:**
- Consumes: `requiredCapabilities`, `degradedCapabilities` from `$lib/app-compat` (Task 2).

- [ ] **Step 1: Wire the module.** Add `required = $derived(new Map(requiredCapabilities(profile).map(r => [r.key, r.reason])))` and `degraded = $derived(new Map(degradedCapabilities(profile).map(d => [d.key, d.note])))`.

- [ ] **Step 2: Per-row behavior** in the `capabilitiesMeta` loop:
  - `{@const checked = …}`; `{@const lock = checked ? required.get(item.key) : undefined}`; `{@const note = checked ? undefined : degraded.get(item.key)}`.
  - `Switch`: `disabled={saving || lock !== undefined}`, `title={lock}`.
  - Under the label: if `required.has(item.key) && !checked` → destructive line "Breaks this app — enable it."; else if `note` → muted line `{note}`.
  Run: `pnpm check` → PASS; `pnpm test` → PASS. Run the Svelte autofixer on the file; fix any real issue.

- [ ] **Step 3: Commit** — `feat(compat): lock capabilities that break the app, warn on degradation`.

---

### Task 4: FilesTab own-file guards

**Files:**
- Modify: `src/lib/components/tabs/FilesTab.svelte`

**Interfaces:**
- Consumes: `ownFileConflict` from `$lib/app-compat` (Task 2).

- [ ] **Step 1: Block new conflicting denies.** In `addPath`, after computing `path` and before cloning, for `field === 'denyRead' || field === 'denyWrite'`: `const conflict = ownFileConflict(profile, field, path); if (conflict) { saveError = conflict; return; }`.

- [ ] **Step 2: Flag existing conflicting entries.** In the `denyWrite` and `denyRead` list rows, `{@const conflict = ownFileConflict(profile, field, entry)}`; when non-null show a small destructive marker/title on the row ("covers this app's own files"). Removal stays allowed.

- [ ] **Step 3: Verify.** `pnpm check` → PASS; `pnpm test` → PASS; Svelte autofixer clean.

- [ ] **Step 4: Commit** — `feat(compat): block deny rules that hide an app's own files`.

---

### Task 5: OverviewTab already-broken banner

**Files:**
- Modify: `src/lib/components/tabs/OverviewTab.svelte`

**Interfaces:**
- Consumes: `requiredCapabilities`, `ownFileConflict` from `$lib/app-compat` (Task 2).

- [ ] **Step 1: Compute broken reasons.** `requiredCapabilities(profile)` filtered to keys currently off → "X is off; the app can't run without it." Iterate `sandbox.filesystem.denyRead`/`denyWrite` through `ownFileConflict` → any non-null adds "A hidden/blocked path covers this app's own files."

- [ ] **Step 2: Render** a warning banner (destructive/amber, matching existing alert styling) above the tab content when reasons exist. `pnpm check` + `pnpm test` → PASS; autofixer clean.

- [ ] **Step 3: Commit** — `feat(compat): surface already-broken profiles on Overview`.

---

### Task 6: Docs + e2e + full gates

**Files:**
- Modify: `docs/catalog.md` (document `own_data_dirs`), `docs/profiles.md` (own-file protection sentence)
- Modify: `e2e/fixtures.ts`, `e2e/ui.spec.ts`

**Interfaces:**
- Consumes: the whole feature (Tasks 1–5).

- [ ] **Step 1: Docs.** `docs/catalog.md`: add `own_data_dirs` to the `[defaults]` example + the deltas sentence ("declared own data/config dirs are kept writable and protected from deny rules"). `docs/profiles.md`: one sentence on own-file + capability protection.

- [ ] **Step 2: E2E fixtures + tests.** Add a `gui` profile fixture with `display` off and one with `ownDataDirs: ['~/.config/E2E']`. Tests:
  - Hardware tab for the display-off gui profile shows the "Breaks this app" warning (and a gui profile with display on shows the switch locked).
  - Adding a `denyRead` entry over an own dir in Files tab is blocked (saveError shown, list unchanged).
  Run: `pnpm test:e2e` → PASS.

- [ ] **Step 3: Full gates.** `pnpm check`, `pnpm test`, `pnpm test:catalog`, `cargo test` (src-tauri), `pnpm test:e2e`, `pnpm test:e2e:gui` (kill stale Vite on :1420 first). All green.

- [ ] **Step 4: Commit** — `docs(compat): own_data_dirs + e2e for crash prevention`.

- [ ] **Step 5: ponytail-review** the branch diff; fix every finding automatically; ask only on a real choice.