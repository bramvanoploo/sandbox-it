# Catalog: privacy-sensitive & big-tech coverage

## Intent & why

The catalog recognizes ~21,500 apps, but the apps users actually worry about are under-covered:

- **Inference servers** are mostly *generated* noise (LM Studio, vLLM, llama.cpp, LocalAI, Jan, GPT4All) with no tuned defaults — only `ollama` is curated.
- **Big-tech suites** (Adobe, MS Office) are absent entirely (only a dead Flash entry). These don't run natively on Linux; they're macOS bundle IDs.
- **AI agents/harnesses** are already well covered (claude, codex, gemini, opencode, goose, aider, crush, kilocode, cursor, windsurf, antigravity, zed, vscode).

Goal: make the **most important** apps recognizable *and* usable out of the box (minimal customization). Not to inflate the count — the user explicitly does not want a 50k target.

## Goals

- Curate the high-value gaps: inference servers, macOS Adobe/Office bundles, a few more big-tech apps.
- Each new entry ships tuned defaults (`own_data_dirs`, `extra_allow_write`, domain allowlists, `chromium_proxy_hint` where relevant) so the wizard needs ~no customization.
- Add **MacPorts** as an ingest source alongside the existing brew/flathub sources (CLI breadth).
- Audit the existing `ai-agent` presets and curated defaults for out-of-box usability; fix gaps found.

## Non-goals

- No 50,000 target; no breadth-for-its-own-sake.
- No MCP-server-specific entries (they're ephemeral `npx`/`uvx` processes that run inside the agent's sandbox already).
- No new categories (stay at 9).
- No classifier-quality overhaul.

## Constraints

- Entries must pass `pnpm catalog:build` validation (schema, matcher collisions, canonical IDs only — never distro-specific wrappers).
- macOS bundle entries only resolve on macOS; on Linux the web versions fall to the `web-browser` category.
- The catalog is bundled as a Tauri resource (`src-tauri/resources/catalog.db`, ~6 MB). Growth to a few tens of MB is acceptable; runtime lookup is indexed SQLite and unaffected.

## Approaches

1. **Focused curation + MacPorts source (chosen).** Hand-written curated TOMLs for the named gaps, plus MacPorts added as an ingest source, plus a preset/default audit. Quality over count; directly serves "most important ones."
2. **Source-driven scale-up (rejected).** Run the LLM classifier over thousands of new candidates and curate winners on top. More noise, more classification cost; doesn't serve "most important."
3. **Audit only (rejected).** Fix presets/defaults for what exists; leaves the named Adobe/Office/inference gaps.

## What gets built

**A. Curated entries (~25–40), hand-written TOMLs:**

- *Inference servers* — `lm-studio`, `vllm`, `llama.cpp` (`llama-server`), `localai`, `jan`, `gpt4all`, `koboldcpp`. Category `background-service`; `app_type` gui where the app is a GUI client, cli where it's a server. Defaults: model/cache dirs writable, localhost ports allowed, `chromium_proxy_hint` off.
- *macOS Adobe bundles* — Photoshop, Lightroom Classic, Premiere Pro, After Effects, Illustrator, Acrobat/Reader. Category per fit: `video-creative` for Premiere/After Effects; image/PDF apps → `desktop-utility` (no graphics category exists — judgment call, builder may adjust).
- *macOS MS Office bundles* — Word, Excel, PowerPoint, Outlook, OneNote, Teams. Category `productivity-chat` (matches LibreOffice).
- *A few more big-tech* — builder picks a minimal set (candidates: Zoom, WhatsApp, OneDrive, Dropbox, iCloud).

**B. MacPorts ingest source** in `scripts/ingest-catalog-sources.ts`: normalize MacPorts ports (name + description) into `Candidate`, feed the existing classify pipeline, commit passing generated TOMLs. Exact index (ports.macports.org API vs the GitHub ports-tree Portfiles) is the builder's call.

**C. Preset/defaults audit:** review the `ai-agent` presets (`project-only`, `local-offline`, `full-dev`) and existing curated entries' defaults; fix `own_data_dirs`/domain gaps found so users customize as little as possible.

## Left to the builder

- Exact canonical bundle IDs (verify, don't guess).
- Exact MacPorts endpoint and normalization shape.
- Which extra big-tech apps to add (keep minimal).
- Category fit for image-editing Adobe apps.

## Builder-check outcomes (calls made)

The reviewer raised four forks; all are settled here as my calls (correct any you disagree with):

1. **Audit bar (section C):** fix *concrete, verifiable* gaps in the ~68 curated entries via TOML `defaults` first. Shared preset edits in `presets.rs` (+ the duplicated TS mirror in `build-catalog.ts`, already out of sync, + Rust tests) only where a gap is clearly wrong and low-risk (e.g. a missing localhost port) — not exhaustive per-app domain research, and no security-relevant allowlist widening without a concrete reason.
2. **GUI inference clients in `background-service`:** use `defaults.extra_capabilities` deltas (the existing mechanism) to grant display/GPU/portals/clipboard on `lm-studio`, `jan`, `gpt4all`. Keeps the `background-service` presets and their `test_background_service_disables_all_capabilities` invariant untouched. (Verify the delta mechanism resolves as expected during planning.)
3. **MacPorts scope:** *filtered* ingest — only app-like ports (user-facing executables/apps), not the full ~42k index (which is full of libraries and language modules that would become bogus `binary` matchers). This honors the "no noise / no breadth-for-its-own-sake" constraint. Exact filter is the builder's call.
4. **Inference-entry domains:** ship **zero** extra domains on inference entries. Catalog `defaults` deltas apply to *every* preset of the category, so adding model-download domains would pollute the no-internet `localhost-only` preset. Online use relies on the category's online preset; no schema/preset-specific-delta work.