# Catalog

The catalog maps known applications to a category, app type, and preset overrides so the wizard can recognize an app instead of asking. It is designed to scale to ~10,000+ apps with zero runtime memory cost.

## Sources

- **Curated entries** (~66): hand-written `catalog/apps/<letter>/<id>.toml` files covering top Linux/macOS apps across all categories.
- **Generated entries** (~21,400): batch-classified from open registries (Flathub AppStream, Homebrew, popularity rankings) by `scripts/ingest-catalog-sources.ts` + `scripts/classify-catalog.ts` against a local OpenAI-compatible LLM, committed as TOML.

## Authoring format

One small TOML per app under `catalog/apps/<first-letter>/<id>.toml`:

```toml
id = "antigravity"
name = "Antigravity"
category = "ai-agent"
app_type = "gui"        # gui | tui | cli
tier = "curated"        # curated | generated

[match]
desktop_ids = ["antigravity"]
flatpak_ids = []
bundle_ids = ["com.google.antigravity"]
binaries = ["antigravity"]

[defaults]
chromium_proxy_hint = true
working_dir = "~/Projects"
extra_allow_write = ["~/.config/Antigravity"]
extra_allowed_domains = ["generativelanguage.googleapis.com:443"]
own_data_dirs = ["~/.local/share/Antigravity"]
```

Entries inherit the category preset and specify only deltas (`extra_allow_write`, `extra_allowed_domains`, `own_data_dirs`, `extra_capabilities`, `chromium_proxy_hint`, per-preset summaries). The declared own data/config dirs (`own_data_dirs`) are seeded as writable and protected from deny rules in the UI. Only canonical upstream identifiers are allowed — never distro-specific wrapper IDs.

## Build & lookup

`pnpm catalog:build` (Bun, `scripts/build-catalog.ts`) validates every entry (schema, matcher collisions, distro-specific IDs) and resolves each preset to a full `SandboxRuntimeConfig` validated with the runtime's Zod schema, then compiles everything into a single SQLite `src-tauri/resources/catalog.db` (bundled as a Tauri resource):

```sql
CREATE TABLE apps (id TEXT PRIMARY KEY, name TEXT, category TEXT, app_type TEXT, tier TEXT, payload_json TEXT);
CREATE TABLE matchers (kind TEXT, value TEXT, app_id TEXT, PRIMARY KEY (kind, value));
```

Rust `lookup_catalog_app` (src-tauri/src/catalog.rs) matches with precedence: `desktop_id` → `flatpak_id` → `bundle_id` → `binary`. A hit gives the wizard its 2-step flow; a miss falls back to the 3-step heuristic wizard.

`pnpm catalog:validate` runs the same checks without writing the database.

Full design rationale and per-feature specs live in [docs/superpowers/specs/](superpowers/specs/).