# Inference Server Selection (Design)

**Date:** 2026-12-19
**Status:** approved in conversation

## Intent & why

AI agents/harnesses (OpenCode, Claude Code, …) talk to an inference server. Today the user must hand-edit `host:port` allow rules (or accept `local-offline`'s hardcoded trio) to point a sandboxed agent at their Ollama/LM Studio/llama.cpp/vLLM/Splash/etc. The request: pick the inference server(s) in the UI, get an instant reachability confirmation, and get automatic help when the default port doesn't answer (custom port, another machine on the home network, installed-but-not-running).

## Goals

- A list of configured inference servers per profile (multiple instances of the same type allowed, local and network-hosted side by side).
- Selection in the wizard's Protection step (ai-agent only) and, after creation, a card in the Network tab (ai-agent only).
- Probe-on-select with a visible ✓/✗ result; failure path: scan loopback for live servers on other ports, "installed but not running" hint, and host (IP/domain) + port override for remote instances.
- Rules land in `network.allowedDomains` (enforcement truth); a UI-only `inferenceServers` marker on the profile drives the cards.

## Non-goals

- Cloud API providers (Anthropic/OpenAI/Google already in presets; others via manual domain entry).
- Auto-starting servers, per-entry model selection, WSL/NAT host detection (custom host covers WSL; a hint line suffices).
- Network-tab expert controls changes.

## Decisions (from conversation)

1. **Host override is always available** per entry (prefilled `localhost` for known types, editable to any IP/domain) — a detected local instance never blocks adding a network-hosted one.
2. **Explicit choice replaces** the `local-offline` preset's loopback entries when any entry is configured; no inference entries → preset untouched.
3. **Rule shapes:** loopback host (`localhost`/`127.0.0.1`) → add both `localhost:P` and `127.0.0.1:P`; other hosts → `host:P`. Deduped. Removing an entry removes its rules.
4. **Frontend owns the merge** (it already owns domain edits in NetworkTab); backend stores/validates the marker only.
5. **Probe runs host-side from the GUI** — faithful, since the sandbox proxy runs on the same host and dials the same target.

## Server catalog (default ports, researched 2026-12-19)

Strata 8080 · Ollama 11434 · LM Studio 1234 · llama.cpp / llama-swap 8080 · vLLM 8000 · SGLang 30000 · Jan 1337 · GPT4All 4891 (opt-in server) · Splash 8000 (Apple Silicon only) · TabbyAPI 5000 · KoboldCpp 5001 · LocalAI 8080 · TGI 8080 · MLX 8080 (macOS) · Custom (host+port).

## Changes

1. **Backend** — new `src-tauri/src/inference.rs`: `inference_probe(host, port)` (TCP connect + `GET /v1/models`, fallback `GET /health`, 2s timeouts, std-only, no new deps), `inference_scan(host, ports)`, `inference_installed(server_id)` (coarse PATH/app presence). Register in `lib.rs`.
2. **Profile schema** — `AppProfile.inference_servers: Option<Vec<{serverId, host, port}>>` (UI-only, like `expertMode`); light validation on save (non-empty serverId/host, port 1–65535).
3. **Creation merge** — `CreateProfileInput.inference_servers`; `create_from_preset` appends the entry rules and, when the list is non-empty, strips loopback-host rules from ai-agent presets (replaces local-offline trio).
4. **Frontend** — shared `InferenceServersCard.svelte` (list, add/edit form, probe button, scan + installed fallbacks, remove) used in `AddAppWizard.svelte` Protection step (ai-agent) and `NetworkTab.svelte` (ai-agent). TS helper computes/adds/removes rules from entries; duplicate entries (same type+host+port) rejected.

## Touchpoints

- `src-tauri/src/inference.rs` (new), `lib.rs`, `profiles/schema.rs`, `profiles/store.rs`, `profiles/presets.rs` (loopback strip helper).
- `src/lib/components/InferenceServersCard.svelte` (new), `wizard/AddAppWizard.svelte`, `tabs/NetworkTab.svelte`, `src/lib/api/inference.ts` (new), `src/lib/types/profile.ts`.
- Tests: Rust (creation merge/strip, entry validation), TS (rule add/remove helpers); manual smoke probe against a live server.

## Known limits

- Manually editing the same `host:port` in the Network tab and then removing the entry can drop the manual rule (dedup hides it while both exist). Accepted.
- "Installed" detection is coarse (binary/app presence), best-effort.

## Revision 1 (2026-12-19): dedicated Inference step

The wizard moves `InferenceServersCard` out of the Protection step into its own final step
(ai-agent only): catalog hit → Application → Protection → Inference; miss → Application →
Category → Protection → Inference. Protection's primary button becomes "Next: Inference";
the Inference step holds the card plus Back + "Create Sandbox Profile". Empty entries mean
skip — same semantics as no entries today. Non-ai-agent flows unchanged. Touches only
`AddAppWizard.svelte`: step union extended to 4, `protectionStep` derived, stepItems gains a
trailing Inference item; step-indicator gating generalized to `protectionStep`.

## Revision 2 (2026-12-19): vendor-locked agents + commercial endpoints

`LOCKED_INFERENCE_APP_IDS` (antigravity×3, cursor×2, copilot×2, gemini×2, kiro) hides the
Inference step in the wizard and the card in the Network tab — these agents can't use custom
servers, so entries would be dead config. `project-only` and `full-dev` gain
`openrouter.ai:443`, `chatgpt.com:443`, `api.githubcopilot.com:443` for agents connecting to
commercial backends; `local-offline` untouched. Catalog gains curated `crush` and `kilocode`
(tui); Roo Code/Continue are extension-only (no matchable install id) and OpenHands/SWE-agent
are Docker-oriented, so they stay out. Strata added to the server catalog at 8080 (no forks).