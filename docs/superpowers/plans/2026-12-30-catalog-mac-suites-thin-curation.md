# macOS suites + thin-entry curation — Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Add the 8 missing macOS suite bundle entries and curate 4 popular thin generated entries (Darktable, RawTherapee, MuseScore, LosslessCut) with tuned defaults.

**Architecture:** All data-only TOML edits under `catalog/apps/`. macOS suites are bundle-id-only entries (macOS resolves them; Linux ignores). Curated moves replace the `generated/` file with a letter-dir `tier=curated` entry, adding flatpak/bundle matchers and `own_data_dirs` only where `derive_own_data_dirs` (case-sensitive, name-shaped) misses. No new code, no new categories.

**Tech Stack:** Bun + TypeScript catalog scripts, TOML data, SQLite output.

**Spec:** `docs/superpowers/specs/2026-12-30-catalog-mac-suites-thin-curation-design.md`

## Global Constraints

- Entries must pass `pnpm catalog:validate` (schema, matcher collisions, canonical IDs).
- macOS bundle entries resolve only on macOS; no Linux binary matcher for mac-only suites.
- Keep the 9 categories; iWork → `productivity-chat` (matches MS Office).
- Add `own_data_dirs` only where derivation misses (versioned or case-mismatched dirs); do not add redundant ones for lowercase name-shaped dirs.
- No new code, no preset edits, no new categories.

## Review Focus

- A macOS bundle ID is wrong → dead matcher on macOS only; Linux validation can't catch it. Pin: spot-check each Apple ID against a known reference and flag anything unverifiable (Task 1, Step 1).
- A curated matcher collides with an existing generated/curated entry → `catalog:validate` collision check catches it (Task 2, Step 3).
- An `own_data_dirs` path doesn't match the app's real dir → grants a wrong dir. Pin: verify MuseScore/LosslessCut dirs against upstream before writing (Task 2, Step 1).
- Redundant `own_data_dirs` for already-derived dirs → harmless but noise. Pin: only Darktable/RawTherapee are derivation-covered; skip their `own_data_dirs` (Task 2).

---

### Task 1: macOS suite bundle entries

**Files:**
- Create: `catalog/apps/f/final-cut-pro.toml`, `catalog/apps/l/logic-pro.toml`, `catalog/apps/l/garageband.toml`, `catalog/apps/i/imovie.toml`, `catalog/apps/p/photos.toml`, `catalog/apps/p/pages.toml`, `catalog/apps/p/numbers.toml`, `catalog/apps/p/keynote.toml`

**Interfaces:** consumes `match.bundle_ids`; produces catalog entries; no code interfaces.

Entry table (id / name / category / bundle_ids):

| id | name | category | bundle_ids |
|----|------|----------|------------|
| `final-cut-pro` | Final Cut Pro | video-creative | `["com.apple.finalcutpro"]` |
| `logic-pro` | Logic Pro | audio-production | `["com.apple.logic.pro"]` |
| `garageband` | GarageBand | audio-production | `["com.apple.garageband"]` |
| `imovie` | iMovie | video-creative | `["com.apple.iMovie"]` |
| `photos` | Photos | desktop-utility | `["com.apple.photos"]` |
| `pages` | Pages | productivity-chat | `["com.apple.iWork.Pages"]` |
| `numbers` | Numbers | productivity-chat | `["com.apple.iWork.Numbers"]` |
| `keynote` | Keynote | productivity-chat | `["com.apple.iWork.Keynote"]` |

- [ ] **Step 1: Spot-check Apple bundle IDs**

Confirm each ID against a known reference (Apple developer docs / MDM bundle-ID lists). Flag any that can't be confirmed; do not silently ship unverified IDs. Check no collision with existing `com.apple.*` (only `safari.toml` exists).

- [ ] **Step 2: Write the eight TOML files**

Follow the table exactly. `tier = "curated"`, `app_type = "gui"`, bundle-only `[match]`, no `[defaults]`.

- [ ] **Step 3: Validate**

Run: `pnpm catalog:validate`
Expected: `✓ … catalog entries, … resolved configs valid` (no collisions).

- [ ] **Step 4: Commit**

```bash
git add catalog/apps
git commit -m "feat(catalog): curated macOS suite bundle entries (Apple pro apps + iWork + Photos)"
```

---

### Task 2: Curate the four thin entries

**Files:**
- Delete: `catalog/apps/generated/darktable.toml`, `…/rawtherapee.toml`, `…/musescore.toml`, `…/losslesscut.toml`
- Create: `catalog/apps/d/darktable.toml`, `catalog/apps/r/rawtherapee.toml`, `catalog/apps/m/musescore.toml`, `catalog/apps/l/losslesscut.toml`

**Interfaces:** consumes `defaults.own_data_dirs`, `match.flatpak_ids`/`binaries`; produces curated entries; no code interfaces.

- [ ] **Step 1: Verify the two non-derived config dirs**

Derivation already covers `~/.config/darktable` and `~/.config/rawtherapee` (lowercase, name-shaped) — add **no** `own_data_dirs` for those. For **MuseScore** (versioned `~/.config/MuseScore3`/`MuseScore4`) and **LosslessCut** (Electron, likely `~/.config/LosslessCut` case), confirm the exact dir from upstream docs and add `own_data_dirs` only for the versioned/case-mismatched form.

- [ ] **Step 2: Write the four curated TOMLs**

| id | category | match | defaults |
|----|----------|-------|----------|
| `darktable` | video-creative | flatpak `["org.darktable.Darktable"]`, binaries `["darktable"]` | — (derived) |
| `rawtherapee` | video-creative | binaries `["rawtherapee"]` | — (derived) |
| `musescore` | audio-production | flatpak `["org.musescore.MuseScore"]`, binaries `["musescore"]` | `own_data_dirs` per Step 1 |
| `losslesscut` | video-creative | binaries `["losslesscut"]` | `own_data_dirs` per Step 1 |

`tier = "curated"`, `app_type = "gui"`. `git rm` each generated file first.

- [ ] **Step 3: Validate**

Run: `pnpm catalog:validate`
Expected: PASS (collision check confirms no duplicate matchers).

- [ ] **Step 4: Run script tests**

Run: `pnpm test:catalog`
Expected: PASS.

- [ ] **Step 5: Commit**

```bash
git add catalog/apps
git commit -m "feat(catalog): curate Darktable, RawTherapee, MuseScore, LosslessCut"
```

---

### Final verification

- [ ] **Step 1: Rebuild catalog**

Run: `pnpm catalog:build`
Expected: `✓ … entries, … configs valid` + `✓ wrote src-tauri/resources/catalog.db`. Commit `catalog.db`.

- [ ] **Step 2: Whole test suite**

Run: `pnpm test`
Expected: PASS.