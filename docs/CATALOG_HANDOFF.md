# Sandbox-It App Catalog — Architecture & Local-LLM Handoff

## 1. Context & Current State

- **Repository:** `/home/bram/Projects/sandbox-it` (Tauri v2 + Rust + Svelte 5 + TypeScript + Tailwind CSS v4 + `shadcn-svelte`, managed with `pnpm`)
- **Sandbox Engine:** `/home/bram/Projects/sandbox-runtime` (`@bramvanoploo/sandbox-runtime` v0.9.1) compiled headless via `scripts/build-sidecar.sh`
- **Required reading before editing code:**
  1. `AGENTS.md`
  2. `docs/HANDOFF.md`
  3. `../sandbox-runtime/specs/sandbox-runtime-spec.md`
- **Current branch:** `feat/wizard-category-detection` (Milestones 1–5 merged in `main`)
  - 9 base categories and 21 presets live in `src-tauri/src/profiles/presets.rs`
  - Confidence-based heuristic category detection lives in `src/lib/category-detection.ts`
  - Add-app wizard lives in `src/lib/components/wizard/AddAppWizard.svelte`

---

## 2. Goal

Add a lightweight, maintainable application catalog (designed to scale cleanly to ~10,000 popular Linux and macOS apps) that maps known applications to their base `AppCategory` and app-specific preset overrides.

### Wizard Behavior
- **Catalog hit:** Skip the Category step and present a **2-step wizard** (`1. Application` → `2. Protection`).
  - Show a compact recognition banner at the top of Step 2:
    > *Recognized as **<App>** (<Category Label>)* · **Change category**
  - Clicking **Change category** lets the user switch back to the category selector if they want to override the catalog choice.
- **Catalog miss** (custom scripts, internal tools, unknown apps): Fall back to the existing **3-step wizard** (`1. Application` → `2. Category` → `3. Protection`), keeping `suggestCategoryForApp()` as the fallback heuristic.

---

## 3. Hard Constraints

1. **Strictly OS- and distro-agnostic catalog entries:**
   - Never include distro-specific wrappers, desktop-environment launchers, or OS-specific hacks (e.g., never store `org.omarchy.*`, `omarchy-agent`, or distro-patched launcher IDs) in catalog files.
   - Store only **canonical upstream application identifiers** (`desktop_ids`, `flatpak_ids`, `bundle_ids`, `binaries`).
   - Distro-specific wrappers fall back to runtime command/name heuristics.
2. **Zero RAM/CPU bloat:**
   - Never ship 10,000 loose TOML/JSON files in the runtime app and never load the full catalog into Svelte/JS memory.
   - Compile authoring TOML files into a single read-only indexed SQLite database (`catalog.db`) bundled as a Tauri resource.
   - Expose a single indexed lookup command in Rust (`lookup_catalog_app`).
3. **Inheritance + Deltas (No Config Duplication):**
   - Every catalog entry inherits from one of the 9 existing `AppCategory` values:
     `ai-agent`, `web-browser`, `audio-production`, `video-creative`, `productivity-chat`, `system-utility`, `desktop-utility`, `cli-tool`, `background-service`.
   - Catalog entries only specify what differs from the inherited category and its base presets.
4. **1:1 `SandboxRuntimeConfig` compatibility:**
   - Every resolved preset must pass `@bramvanoploo/sandbox-runtime` strict Zod schema validation.
   - Open internet must always use `network.disabled = true` (never wildcard `*` in `allowedDomains`).

---

## 4. Authoring Format (`catalog/apps/<first-letter>/<id>.toml`)

Store one small TOML file per application under `catalog/apps/<first-letter>/<id>.toml` (e.g. `catalog/apps/a/antigravity.toml`). Keep diffs small and merge-conflict-free for both humans and automated agents.

```toml
# catalog/apps/a/antigravity.toml
id = "antigravity"
name = "Antigravity"
category = "ai-agent"
app_type = "gui" # gui | tui | cli
tier = "curated" # curated | generated

[match]
desktop_ids = ["antigravity"]          # Canonical Linux .desktop IDs (without .desktop)
flatpak_ids = []                       # Canonical Flathub App-IDs (if applicable)
bundle_ids = ["com.google.antigravity"] # Canonical macOS CFBundleIdentifier
binaries = ["antigravity"]             # Canonical executable basenames

[defaults]
chromium_proxy_hint = true
working_dir = "~/Projects"
extra_allow_write = ["~/.config/Antigravity"]
extra_allowed_domains = ["generativelanguage.googleapis.com:443"]
note = "Protects SSH & cloud keys while keeping workspace edits and AI APIs working."

# Optional capability overrides merged onto the inherited preset capabilities
[defaults.extra_capabilities]
# display = true

# Optional: tailor specific presets inherited from the base category
[presets.project-only]
summary = "Can edit your chosen project folder and talk to Antigravity AI services; blocks SSH & cloud keys."
```

---

## 5. Compiled Runtime Format (`catalog.db`) & Rust Lookup

### SQLite Schema
Compile all TOML files into two indexed tables:

```sql
CREATE TABLE apps (
  id TEXT PRIMARY KEY,
  name TEXT NOT NULL,
  category TEXT NOT NULL,
  app_type TEXT NOT NULL,
  tier TEXT NOT NULL,
  payload_json TEXT NOT NULL
);

CREATE TABLE matchers (
  kind TEXT NOT NULL,   -- 'desktop_id' | 'flatpak_id' | 'bundle_id' | 'binary'
  value TEXT NOT NULL,  -- normalized lowercase identifier
  app_id TEXT NOT NULL REFERENCES apps(id),
  PRIMARY KEY (kind, value)
);
```

### Rust Lookup (`src-tauri/src/catalog.rs`)
- Resolve `catalog.db` via Tauri's bundled resource path.
- Precedence order in `lookup_catalog_app(query: CatalogLookupQuery) -> Option<ResolvedCatalogApp>`:
  1. `desktop_id` (stripped of `.desktop`, lowercased)
  2. `flatpak_id`
  3. `bundle_id`
  4. `binary` (command basename, lowercased)
- Return the matched app metadata, `category`, `app_type`, `defaults`, and resolved presets so `AddAppWizard.svelte` can render Step 2 directly.

### Merging Catalog Deltas into Profile Creation
- Extend `CreateProfileInput` / `ProfileStore::create_from_preset` in `src-tauri/src/profiles/store.rs` to accept optional catalog delta fields (`extra_allow_write`, `extra_allowed_domains`, `extra_capabilities`, `chromium_proxy_hint`) and merge them cleanly on top of `build_preset_sandbox(category, preset_id, app_type, working_dir)` without breaking existing category-based creation.

---

## 6. Validation & Build Pipeline (`scripts/build-catalog.ts`)

Write a fast Bun script `scripts/build-catalog.ts` (and wire `pnpm catalog:build` / `pnpm catalog:validate` in `package.json`) that:
1. Reads all `catalog/apps/*/*.toml` files.
2. Validates every field against strict Zod/schema rules (valid `id` slug, valid `category`, valid `app_type`, non-empty `[match]`, valid preset override keys).
3. Rejects matcher collisions (`kind` + normalized `value` must map to at most one `app_id`) and rejects OS/distro-specific wrapper identifiers.
4. Resolves every preset for each app into a full `SandboxRuntimeConfig` and validates all configs directly in Bun using `../sandbox-runtime`'s Zod schema (fast in-process check, scaling to 10,000+ apps in seconds).
5. Writes the compiled SQLite database to `src-tauri/resources/catalog.db` (and registers it in `src-tauri/tauri.conf.json` `bundle.resources`).

---

## 7. Phased Implementation Checklist

### Phase 1 — Foundation + Curated Seed (~50–100 Apps)
1. Define the TOML catalog schema and build `scripts/build-catalog.ts` (validation + SQLite compiler).
2. Seed ~50–100 `tier = "curated"` TOML files covering top Linux/macOS apps across all 9 categories (browsers, AI coding apps/IDEs, audio/video production, productivity/chat, system utilities, desktop utilities, CLI tools, background/MCP services) using strictly upstream IDs.
3. Add `rusqlite` (bundled) or `sqlx`/lightweight SQLite reader in `src-tauri/Cargo.toml`, bundle `catalog.db` as a Tauri resource, and implement `src-tauri/src/catalog.rs` + `lookup_catalog_app` command + unit tests.
4. Merge optional catalog deltas into `ProfileStore::create_from_preset` and add unit tests confirming merged configs still pass `srt-sidecar --check-env --settings`.
5. Wire `lookupCatalogApp` into `src/lib/components/wizard/AddAppWizard.svelte` to render the 2-step flow on catalog hits (with *"Recognized as … · Change category"*) and 3-step flow on misses.
6. Verify everything:
   ```bash
   pnpm catalog:validate && pnpm check && pnpm test && pnpm build && (cd src-tauri && cargo test && cargo check)
   ```

### Phase 2 — Scale to ~10,000 Apps Using Local OpenAI-Compatible LLM (`10.0.0.205`)
1. Write a metadata ingestion script (`scripts/ingest-catalog-sources.ts`) pulling structured open-source registries (Flathub AppStream metadata, Homebrew Casks & Formulae, Arch pkgstats / Debian Popcon popularity rankings, Firejail profile capability hints).
2. Batch-classify unknown popular apps into `tier = "generated"` TOML files by calling your local OpenAI-compatible server (`http://10.0.0.205:<port>/v1/chat/completions`) with structured JSON/TOML output constrained to the 9 categories and upstream identifiers only.
3. Run `scripts/build-catalog.ts` as an automated gate in the loop: automatically reject/quarantine or retry any entry with invalid schema, duplicate matchers, OS-specific wrappers, or `sandbox-runtime` Zod failures until all compiled entries validate cleanly.
