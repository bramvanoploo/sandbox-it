# Privacy-sensitive & big-tech catalog coverage — Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Add curated catalog entries for the most important privacy-sensitive apps (inference servers) and big-tech suites (macOS Adobe/Office), add MacPorts as an ingest source, and fix concrete out-of-box usability gaps in existing curated entries.

**Architecture:** All new apps are hand-written TOML entries under `catalog/apps/<letter>/<id>.toml` validated by `pnpm catalog:build`/`catalog:validate`. GUI inference clients live in `background-service` and gain display/GPU via `defaults.extra_capabilities` deltas (existing mechanism). MacPorts is a new pure normalizer + fetcher in `scripts/ingest-catalog-sources.ts`, filtered to drop library ports.

**Tech Stack:** Bun + TypeScript (catalog scripts, `bun:test`), TOML data, SQLite output (`bun:sqlite`).

**Spec:** `docs/superpowers/specs/2026-12-29-catalog-privacy-bigtech-design.md`

## Global Constraints

- Entries must pass `pnpm catalog:validate` (schema, matcher collisions, canonical IDs only — no distro wrappers).
- macOS bundle entries resolve only on macOS; Linux relies on `web-browser` for web versions.
- Inference entries ship **zero** `extra_allowed_domains` (deltas apply to every preset; domains would pollute the no-internet `localhost-only` preset).
- GUI inference clients use `defaults.extra_capabilities` for display/GPU; do **not** edit `background-service` presets or their `test_background_service_disables_all_capabilities` test.
- MacPorts ingest is filtered: drop library ports; no breadth-for-its-own-sake.
- No new categories (stay at 9). No MCP-server entries.

## Review Focus

- A GUI inference client in `background-service` without `extra_capabilities` launches with no display → Task 1 pins display/GPU on every GUI inference entry.
- A new matcher collides with an existing generated entry → `catalog:validate` collision check catches it (Task 1/2 verification step).
- MacPorts language modules (e.g. `py311-requests`) ingested as bogus binary matchers → filtered normalizer, pinned by test (Task 3).
- An inference entry leaking model-download domains into `localhost-only` → zero-domain rule; existing allowed-domains/wildcard tests guard it (Task 1).
- `ollama` cannot write its model dir (`~/.ollama`) out of the box → Task 1 adds `own_data_dirs`.

---

### Task 1: Curated inference-server entries + ollama data-dir fix

**Files:**
- Create: `catalog/apps/j/jan.toml`, `catalog/apps/k/koboldcpp.toml`, `catalog/apps/l/lm-studio.toml`, `catalog/apps/l/localai.toml`, `catalog/apps/l/llama-cpp.toml`, `catalog/apps/v/vllm.toml`, `catalog/apps/g/gpt4all.toml`
- Modify: `catalog/apps/o/ollama.toml` (add `own_data_dirs = ["~/.ollama"]`)

**Interfaces:**
- Consumes: `defaultsSchema` fields `own_data_dirs`, `extra_capabilities` (keys from `CAPABILITY_KEYS`) in `scripts/build-catalog.ts`.
- Produces: catalog entries resolvable by `lookup_catalog_app`; no new code interfaces.

Entry table (id / name / category / app_type / matchers / defaults):

| id | name | category | app_type | match | defaults |
|----|------|----------|----------|-------|----------|
| `vllm` | vLLM | background-service | cli | binaries `["vllm"]` | `own_data_dirs = ["~/.cache/huggingface"]` |
| `llama-cpp` | llama.cpp | background-service | cli | binaries `["llama-server", "llama-cli"]` | — |
| `localai` | LocalAI | background-service | cli | binaries `["local-ai"]` | — |
| `koboldcpp` | KoboldCPP | background-service | cli | binaries `["koboldcpp"]` | — |
| `lm-studio` | LM Studio | background-service | gui | binaries `["lmstudio", "lms"]` | `extra_capabilities = { display, gpu, desktopPortals, clipboard }`, `own_data_dirs = ["~/.lmstudio"]` |
| `jan` | Jan | background-service | gui | binaries `["jan"]` | `extra_capabilities = { display, gpu, desktopPortals, clipboard }`, `own_data_dirs = ["~/.jan"]` |
| `gpt4all` | GPT4All | background-service | gui | binaries `["gpt4all"]` | `extra_capabilities = { display, gpu, desktopPortals, clipboard }` |

- [ ] **Step 1: Verify matchers against real apps**

Run `which <binary>` / check macOS `Info.plist` bundle ids for each; drop or rename any matcher that doesn't exist upstream. Confirm none collide with existing generated entries (`grep -r '<binary>' catalog/apps/generated`).

- [ ] **Step 2: Write the seven TOML files and the ollama fix**

Follow the table exactly. `ollama.toml` gains a `[defaults]` table with `own_data_dirs = ["~/.ollama"]` (keep existing `[match]`). GUI entries set `extra_capabilities` with all four keys `true`. No `extra_allowed_domains` on any entry.

- [ ] **Step 3: Validate**

Run: `pnpm catalog:validate`
Expected: `✓ … catalog entries, … resolved configs valid` (no collisions, all presets resolve).

- [ ] **Step 4: Run script tests**

Run: `pnpm test:catalog`
Expected: PASS (existing `resolveEntryConfigs` delta test already covers `extra_capabilities`).

- [ ] **Step 5: Commit**

```bash
git add catalog/apps
git commit -m "feat(catalog): curated inference-server entries + ollama data dir"
```

---

### Task 2: Curated macOS big-tech bundle entries (Adobe + Office)

**Files:**
- Create: `catalog/apps/a/adobe-*.toml` (Photoshop, Lightroom Classic, Premiere Pro, After Effects, Illustrator, Acrobat Reader), `catalog/apps/m/microsoft-*.toml` (Word, Excel, PowerPoint, Outlook, OneNote, Teams)

**Interfaces:**
- Consumes: `match.bundle_ids` (validated, collision-checked).
- Produces: catalog entries; no new code interfaces.

Entry table:

| id | name | category | app_type | bundle_ids |
|----|------|----------|----------|------------|
| `adobe-photoshop` | Adobe Photoshop | desktop-utility | gui | `["com.adobe.Photoshop"]` |
| `adobe-lightroom-classic` | Adobe Lightroom Classic | desktop-utility | gui | `["com.adobe.LightroomClassic"]` |
| `adobe-premiere-pro` | Adobe Premiere Pro | video-creative | gui | `["com.adobe.PremierePro"]` |
| `adobe-after-effects` | Adobe After Effects | video-creative | gui | `["com.adobe.AfterEffects"]` |
| `adobe-illustrator` | Adobe Illustrator | desktop-utility | gui | `["com.adobe.Illustrator"]` |
| `adobe-acrobat-reader` | Adobe Acrobat Reader | desktop-utility | gui | `["com.adobe.Reader"]` |
| `microsoft-word` | Microsoft Word | productivity-chat | gui | `["com.microsoft.Word"]` |
| `microsoft-excel` | Microsoft Excel | productivity-chat | gui | `["com.microsoft.Excel"]` |
| `microsoft-powerpoint` | Microsoft PowerPoint | productivity-chat | gui | `["com.microsoft.Powerpoint"]` |
| `microsoft-outlook` | Microsoft Outlook | productivity-chat | gui | `["com.microsoft.Outlook"]` |
| `microsoft-onenote` | Microsoft OneNote | productivity-chat | gui | `["com.microsoft.Onenote"]` |
| `microsoft-teams` | Microsoft Teams | productivity-chat | gui | `["com.microsoft.teams"]` |

No `defaults` beyond what's needed; Office apps rely on macOS auto `~/Library/*` allowWrite. Add `own_data_dirs` only if an app needs a non-standard dir.

- [ ] **Step 1: Verify canonical bundle ids**

Confirm each `bundle_ids` against the real app bundle (`/Applications/<App>.app/Contents/Info.plist` `CFBundleIdentifier`); fix any guess that's wrong. Ensure no collision with `com-adobe-flash-player-projector` or generated entries.

- [ ] **Step 2: Write the TOML files**

Follow the table. `tier = "curated"`, `app_type = "gui"`, `category` per table.

- [ ] **Step 3: Validate**

Run: `pnpm catalog:validate`
Expected: PASS.

- [ ] **Step 4: Commit**

```bash
git add catalog/apps
git commit -m "feat(catalog): curated macOS Adobe + Microsoft Office bundles"
```

---

### Task 3: MacPorts ingest source (filtered)

**Files:**
- Modify: `scripts/ingest-catalog-sources.ts`
- Test: `scripts/ingest-catalog-sources.test.ts`

**Interfaces:**
- Consumes: existing `Candidate`, `slugify`, `dedupeAndFilter`, `SOURCE_PRIORITY`.
- Produces: `CandidateSource` extended with `'macports'`; `normalizeMacports(ports: Array<{ name?: string; description?: string; categories?: string[] }>): Candidate[]`; `SOURCE_PRIORITY.macports` (place after `cask`, before `flathub`).

- [ ] **Step 1: Write the failing tests**

Add a `describe('normalizeMacports')` block to `scripts/ingest-catalog-sources.test.ts`:

```ts
it('maps app-like ports to binary candidates', () => {
  expect(normalizeMacports([{ name: 'wget', description: 'Tool for retrieval', categories: ['net'] }])).toEqual([
    { id: 'wget', name: 'wget', summary: 'Tool for retrieval', source: 'macports', binary: 'wget' },
  ]);
});

it('drops library ports', () => {
  expect(normalizeMacports([{ name: 'py311-requests', description: 'lib', categories: ['python'] }])).toEqual([]);
});

it('skips entries without a name', () => {
  expect(normalizeMacports([{ description: 'x' }, null])).toEqual([]);
});
```

- [ ] **Step 2: Run tests to verify they fail**

Run: `bun test scripts/ingest-catalog-sources.test.ts`
Expected: FAIL — `normalizeMacports` is not exported.

- [ ] **Step 3: Implement the normalizer + source wiring**

In `scripts/ingest-catalog-sources.ts`:
- Extend `CandidateSource` to `'flathub' | 'formula' | 'cask' | 'macports'`.
- Add `normalizeMacports` (pure): filter out entries without `name`; drop names matching `/^(py\d*-|R-|ghc-|ocaml-|node-|rust-|perl-|php-|go-|cabal-|gem-)/`; map the rest to `{ id: slugify(name), name, summary: description ?? '', source: 'macports', binary: name }`.
- Add `macports: 1` to `SOURCE_PRIORITY` (ties with `formula: 1`; `cask: 0` stays highest, `flathub: 2` stays lowest — existing priority tests are unaffected).
- Add `fetchMacports()` returning the port list (name + description + categories); wire into `main()` alongside formulae/casks, include in the `dedupeAndFilter` input array.

- [ ] **Step 4: Run tests to verify they pass**

Run: `bun test scripts/ingest-catalog-sources.test.ts`
Expected: PASS.

- [ ] **Step 5: Confirm the endpoint produces data**

Run the ingest for a sample: `bun scripts/ingest-catalog-sources.ts --sample 20` (or the real fetch if the endpoint is confirmed). Expected: MacPorts candidates appear in `catalog/candidates.json` with `source: "macports"`, library ports absent.

- [ ] **Step 6: Commit**

```bash
git add scripts/ingest-catalog-sources.ts scripts/ingest-catalog-sources.test.ts
git commit -m "feat(catalog): add filtered MacPorts ingest source"
```

---

### Task 4: Curated-defaults audit (concrete gaps)

**Files:**
- Modify: existing `catalog/apps/<letter>/<id>.toml` entries with a missing data dir or unusable default.

**Interfaces:**
- Consumes: `defaults.own_data_dirs` / `extra_allow_write`.
- Produces: corrected TOMLs; no new code interfaces.

- [ ] **Step 1: Review the ~68 curated entries**

For each curated entry whose app writes config/data outside the preset's default folders, check whether `own_data_dirs`/`extra_allow_write` covers it. Concrete known gaps to fix: `ollama` (`~/.ollama`, done in Task 1), plus any curated GUI/CLI app whose data dir is neither the category default nor declared. Do **not** widen `extra_allowed_domains` without a concrete reason.

- [ ] **Step 2: Apply fixes via TOML `defaults`**

Edit only the entries with a verified gap. No shared-preset edits unless a gap is clearly wrong and low-risk (per spec call #1).

- [ ] **Step 3: Validate + test**

Run: `pnpm catalog:validate && pnpm test:catalog`
Expected: PASS.

- [ ] **Step 4: Commit**

```bash
git add catalog/apps
git commit -m "fix(catalog): close curated out-of-box data-dir gaps"
```

---

### Final verification

- [ ] **Step 1: Full build**

Run: `pnpm catalog:build`
Expected: `✓ … entries, … configs valid` and `✓ wrote src-tauri/resources/catalog.db`.

- [ ] **Step 2: Whole test suite**

Run: `pnpm test` (and `pnpm test:catalog`)
Expected: PASS.