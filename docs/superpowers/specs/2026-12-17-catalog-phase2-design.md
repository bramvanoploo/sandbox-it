# Catalog Phase 2 — Scale to ~10,000 Apps

Date: 2026-12-17 · Status: approved in conversation (user: "Start with Phase 2")

## Intent and why

Phase 1 shipped a 66-entry curated catalog (TOML → bundled SQLite → indexed Rust lookup).
Phase 2 scales it to ~10,000 apps by ingesting open registries and classifying the unknowns
with the local LLM (`http://10.0.0.205:8080/v1`, model `qwen4-35b-a3b-ukisai-gsq-rco-iq3_xxs`),
using the Phase 1 validator as an automated gate. No UI changes: lookup is already indexed.

## Goals / non-goals

- **Goal:** ~10k `tier = "generated"` entries that pass `pnpm catalog:validate` and the runtime Zod gate.
- **Goal:** canonical upstream identifiers only (flatpak ids, brew formula names/cask tokens) — the LLM never invents identifiers.
- **Non-goal:** Firejail / other sandbox-tool capability hints — skipped by user decision.
- **Non-goal:** popularity ranking (Arch pkgstats / Debian Popcon). brew + flathub alone yield ~9–15k candidates; ranking is deferred to a later refinement.
- **Non-goal:** new categories or schema changes. Entries inherit the 9 `AppCategory` values.

## Sources (all verified reachable on 2026-12-17)

1. **Flathub:** enumerate app ids from the `flathub` GitHub org repo list (paginated, ~40 calls);
   per-app metadata from `https://flathub.org/api/v2/appstream/<id>` (returns id, name, summary, description).
2. **Homebrew:** `https://formulae.brew.sh/api/formula.json` (33 MB, name+desc for all formulae) and
   `https://formulae.brew.sh/api/cask.json` (20 MB).

## Pipeline

1. `scripts/ingest-catalog-sources.ts` — fetch + normalize into `catalog/candidates.json`:
   `{ id, name, summary, source, matchers }`. Matchers come from source data only:
   flatpak id (`flatpak_ids`), brew formula name (`binaries`), cask token (`binaries`).
   Dedupe against the 66 curated matchers and across sources (by name + binary).
2. `scripts/classify-catalog.ts` — batch ~10 apps per `POST /v1/chat/completions`
   (strict JSON: category ∈ 9, appType ∈ gui/tui/cli, defaults deltas). Validate each entry with
   build-catalog's `entrySchema` + collision check + runtime Zod gate. Failures → `catalog/quarantine.jsonl`
   with reasons; retried once with the validation errors echoed; still invalid → stays quarantined.
   Valid results emit `catalog/apps/generated/<letter>/<id>.toml` (`tier = "generated"`).
3. `pnpm catalog:build` remains the final compile gate; `catalog:validate` verifies.

## Operational decisions (my calls)

- **Concurrency: 2** — the LLM box is the same strata server this agent session runs on; throttle so
  classification doesn't starve the session. Env-overridable (`LLM_CONCURRENCY`, `LLM_URL`, `LLM_MODEL`).
- **Checkpointing:** classification results append to a JSONL log; reruns resume from it (full run is
  hours, must be resumable).
- **Smoke mode:** `--limit N` ingests/classifies only the first N candidates before any full run.
- **Batch size 10**, one retry per entry.

## Approaches considered

- **(a) LLM emits identifiers too** — rejected: hallucinated ids violate the canonical-only constraint.
- **(b) Rule-only classification (desktop Categories mapping)** — rejected: 9 categories need judgment
  beyond keyword mapping; that's the LLM's job.
- **(c) Source provides identifiers, LLM classifies category/type/deltas** — chosen: identifiers are
  canonical by construction; the gate catches classification errors.

## What's left to the builder

Exact prompt wording, JSON schema tightening, letter-prefixing of generated files, and dedupe keys.