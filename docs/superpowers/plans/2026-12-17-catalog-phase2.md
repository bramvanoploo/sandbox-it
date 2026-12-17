# Catalog Phase 2 — Implementation Plan

Branch: `feat/wizard-category-detection` (base commit `0a275a9`). Phase 1 is done: 66 curated TOMLs in `catalog/apps/<letter>/`, compiled to `src-tauri/resources/catalog.db`, looked up via `lookup_catalog_app`.

## Context the implementer needs

- **Scripts run under bun.** Tests: `bun test scripts/`. Catalog gate: `pnpm catalog:validate` / `pnpm catalog:build` (both run `scripts/build-catalog.ts`; `--validate-only` for validate).
- **Validator** (`scripts/build-catalog.ts`) exports: `CATEGORIES` (9 values: ai-agent, web-browser, audio-production, video-creative, productivity-chat, system-utility, desktop-utility, cli-tool, background-service), `validateEntry(raw): string[]`, `normalizeMatcher(kind, value)`, `checkCollisions(entries)`, `resolveEntryConfigs(entry)`, `loadCatalogEntries(catalogDir)`.
- **entrySchema** (strict): `id` (`^[a-z0-9][a-z0-9-]*$`), `name` (≥1 char), `category` (9 enum), `app_type` (`gui|tui|cli`), `tier` (`curated|generated`), `match` {desktop_ids, flatpak_ids, bundle_ids, binaries — all default []}, optional `defaults` {chromium_proxy_hint, working_dir, extra_allow_write, extra_allowed_domains, note, extra_capabilities}, optional `presets`. `validateEntry` additionally requires ≥1 matcher and rejects distro/DE wrappers (regex `WRAPPER_RE`).
- **Collisions** are per normalized matcher value: key = `` `${kind}:${normalizeMatcher(kind, value)}` `` mapped to entry id; any duplicate is an error.
- **Loader** (`loadCatalogEntries`) reads every subdirectory of `catalog/apps/` and every `.toml` inside — a directory named `generated` works with no loader change. TOML import uses `{ with: { type: 'toml' } }` (bun).
- **Runtime gate**: `resolveEntryConfigs(entry)` returns configs validated against `SandboxRuntimeConfigSchema` (imported from `../sandbox-runtime`, overridable via `SANDBOX_RUNTIME_DIR`).
- **LLM**: `POST {LLM_URL}/chat/completions`, default `http://10.0.0.205:8080/v1`, model `qwen4-35b-a3b-ukisai-gsq-rco-iq3_xxs` (verified 2026-12-17, 262K ctx). It is the same strata box the agent session runs on — keep concurrency at 2. It may not honor `response_format: json_object`; parse leniently (strip code fences).
- **Sources** (verified reachable 2026-12-17):
  - Flathub IDs: GitHub org repo list `gh api "orgs/flathub/repos?per_page=100&page=N"` (repo name == flatpak id, ~3–4k repos, ~40 pages). Use `gh auth token` (fall back to `GITHUB_TOKEN`); unauthenticated GitHub API is 60 req/h — insufficient.
  - Flathub metadata: `https://flathub.org/api/v2/appstream/<id>` → `{ id, name, summary, description, ... }`. No bulk endpoint exists.
  - Homebrew: `https://formulae.brew.sh/api/formula.json` (33 MB, array of `{ name, desc, ... }`) and `https://formulae.brew.sh/api/cask.json` (20 MB, array of `{ token, name?, desc?, ... }`).
- **Curated matchers** to dedupe against: load the 66 seed entries via `loadCatalogEntries('catalog')` and collect all matcher values.
- **Generated entries commit** (they are catalog source); intermediates (`candidates.json`, `quarantine.jsonl`, `classification-log.jsonl`, `cache/`) are gitignored.

## Task 1: Ingest script (sources → candidates.json)

**Files:** `scripts/ingest-catalog-sources.ts`, `scripts/ingest-catalog-sources.test.ts`. Add `catalog/candidates.json`, `catalog/cache/` to `.gitignore`.

**Candidate shape** (internal): `{ id: string; name: string; summary: string; source: 'flathub' | 'formula' | 'cask'; flatpakId?: string; binary?: string }` — `id` is the slug (`lowercase`, everything not `[a-z0-9-]` → `-`, collapse repeats, trim `-`).

**Pure functions to export and test:**
- `slugify(input): string`
- `normalizeFlathub(repoName: string, appstream?: { name?: string; summary?: string }): Candidate` — matcher is `flatpakId: repoName`; name/summary from appstream when present, else derived from id (last `.`-segment, dots→spaces, keep case).
- `normalizeFormulae(json: unknown[]): Candidate[]` — `binary: name`, name from `name`, summary from `desc ?? ''`.
- `normalizeCasks(json: unknown[]): Candidate[]` — `binary: token`, name from `name ?? token`.
- `dedupeAndFilter(candidates: Candidate[], curatedMatcherValues: Set<string>): Candidate[]`:
  1. Drop candidates whose `flatpakId`/`binary` (lowercased) is in `curatedMatcherValues`.
  2. Cross-source dedupe key: lowercased `binary ?? flatpakId`; priority **cask > formula > flathub** (GUI apps win ties); merged entry keeps the winner's fields.
  3. Drop duplicates within the same source by key.
- `writeCandidates(candidates, path)` → `{ generatedAt: ISO, candidates }` pretty JSON.

**Fetch layer (thin, not unit-tested):**
- GitHub org repos: paginate `per_page=100` until empty page; auth header from `gh auth token` output, fallback `process.env.GITHUB_TOKEN`.
- Flathub appstream per id: concurrency 4, cache each response at `catalog/cache/flathub-<id>.json`, skip fetch when cache file exists.
- brew: one GET each, parse arrays.
- `--sample N`: limit flathub appstream fetches to first N ids and truncate formulae/casks to first N entries each (smoke mode).
- Default flow: flathub ids → appstream metadata → brew → `dedupeAndFilter` against curated → write `catalog/candidates.json`.

**Tests (fixtures inline, no network):** slugify rules; flathub name derivation; formula/cask normalization; curated-value drop; cask>formula priority with matcher preservation; same-source dedupe. ~6 tests.

**Verify:** `bun test scripts/ingest-catalog-sources.test.ts`, then `bun scripts/ingest-catalog-sources.ts --sample 30` and eyeball `catalog/candidates.json` (ids slugged, no curated collisions).

**Commit:** `feat(catalog): ingest flathub/homebrew sources into candidates.json`

## Task 2: Classifier script (candidates → generated TOMLs)

**Files:** `scripts/classify-catalog.ts`, `scripts/classify-catalog.test.ts`. Gitignore `catalog/quarantine.jsonl`, `catalog/classification-log.jsonl`.

**Env:** `LLM_URL` (default `http://10.0.0.205:8080/v1`), `LLM_MODEL` (default `qwen4-35b-a3b-ukisai-gsq-rco-iq3_xxs`), `LLM_CONCURRENCY` (default 2). Flags: `--limit N` (only first N unprocessed candidates).

**Exported, tested pieces:**
- `buildPrompt(batch: Candidate[]): { system: string; user: string }` — system: role, the 9 categories, `app_type` values, defaults rules (emit `working_dir`/`extra_allow_write`/`extra_allowed_domains`/`note` only when clearly warranted; never `extra_capabilities`; never invent ids), output = JSON array of `{ id, category, app_type, defaults? }` matching input ids exactly. User: numbered `id | name | summary | source` lines.
- `parseBatchResponse(text: string): Array<{ id, category, app_type, defaults? }>` — strip ```json fences, `JSON.parse`, require an array; throw on unparseable (caller quarantines the whole batch).
- `assembleEntry(candidate, classification): unknown` — `{ id: candidate.id, name: candidate.name, category, app_type, tier: 'generated', match: flatpakId ? { flatpak_ids: [flatpakId] } : { binaries: [binary] }, defaults? }` (omit `defaults` when empty).
- `entryToToml(entry): string` — hand-rolled minimal serializer for the entry shape (top-level scalars, `[match]`, `[defaults]` tables, arrays inline); omit empty/optional sections.
- `checkIncrementalCollision(entry, seen: Map<string, string>): string | null` — mirrors `checkCollisions` keys (`kind:normalizedValue`), returns the first collision message; `seen` is seeded from curated entries (via `loadCatalogEntries('catalog')` → `validateEntry` → all matcher keys) and extended with each accepted generated entry.

**Flow:** load candidates → skip ids present in `classification-log.jsonl` → batch 10 → `LLM_CONCURRENCY` parallel chat calls (temperature 0.2) → parse → per entry: `validateEntry` + incremental collision + `resolveEntryConfigs` runtime gate → pass: write `catalog/apps/generated/<id>.toml` (via `entryToToml`), append `{ id, status: 'accepted' }` to log; fail: retry once with the validation errors echoed in the prompt; still failing → append `{ id, status: 'quarantined', errors }` to `catalog/quarantine.jsonl` and log.

**Tests (mock `fetch`, no network):** fence-stripped parse; invalid category quarantined with reason; retry echoes errors then quarantines; resume skips logged ids; `assembleEntry` output passes `validateEntry`; `entryToToml` round-trips through a temp `.toml` import + `validateEntry`. ~7 tests.

**Verify:** `bun test scripts/classify-catalog.test.ts`.

**Commit:** `feat(catalog): LLM batch classifier with validation gate and quarantine`

## Task 3: Smoke run (before the full run)

1. `bun scripts/ingest-catalog-sources.ts --sample 30` → inspect candidates.
2. `bun scripts/classify-catalog.ts --limit 20` → inspect `catalog/apps/generated/` (expect ~15–18 accepted, a few quarantined).
3. `pnpm catalog:validate` must pass **with generated entries included**.
4. Fix whatever breaks; commit fixes as `fix(catalog): ...`.

## Task 4: Full run + gate

1. Full ingest (~3–4k flathub appstream fetches + 2 brew downloads; expect ~9–12k candidates after dedupe). Run in background; it is network-bound, not LLM-bound.
2. Full classify: resumable, concurrency 2, batch 10 — hours. Run in background; checkpoint log makes restarts safe.
3. `pnpm catalog:validate` green; `pnpm catalog:build` green; sanity-check DB row count (`sqlite3 src-tauri/resources/catalog.db 'select count(*) from apps'` or equivalent) ≈ candidates accepted + 66.
4. Review quarantine file: if >~10% quarantined, inspect reasons before accepting (systemic prompt/schema bug vs genuinely unclassifiable).
5. Commit scripts + `catalog/apps/generated/` as `feat(catalog): ~N generated entries from registry ingest`.
6. Update `.superpowers/sdd/CATALOG_HANDOFF/progress.md` and mark Phase 2 done in `docs/CATALOG_HANDOFF.md` status if it tracks phases.

## Out of scope (do not build)

Popularity ranking (pkgstats/Popcon), Firejail/other sandbox-tool hints, UI changes, new categories, schema changes.