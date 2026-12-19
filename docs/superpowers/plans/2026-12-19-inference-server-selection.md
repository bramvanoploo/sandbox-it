# Inference Server Selection — Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Let users pick one or more inference servers (Ollama, LM Studio, llama.cpp, vLLM, …, or custom host) for ai-agent profiles, with instant reachability checks and fallbacks for custom ports / remote instances.

**Architecture:** Rules live in `network.allowedDomains` (enforcement truth); a UI-only `inferenceServers` marker on the profile drives the cards. A std-only Rust module probes/scan/installed-checks; one shared Svelte card serves the wizard's Protection step and the Network tab. Frontend owns rule merging; backend validates the marker.

**Tech Stack:** Tauri v2 (Rust backend, std-only networking), Svelte 5 runes, shadcn-svelte, vitest, cargo test.

**Spec:** `docs/superpowers/specs/2026-12-19-inference-server-selection-design.md`

## Global Constraints

- No new Cargo dependencies (std `TcpStream` + hand-written HTTP/1.1 GET only); no new npm dependencies.
- Commands are registered snake_case in `src-tauri/src/lib.rs` `invoke_handler`.
- Probe timeouts: TCP connect 1s, HTTP read 2s; scan parallelizes with `std::thread`.
- Entry shape everywhere: `{ serverId, host, port }` (camelCase on the wire).
- Loopback hosts are `localhost`, `127.0.0.1`, `::1`; a loopback entry produces rules `localhost:P` + `127.0.0.1:P`, any other host produces `host:P`.
- Tests: `cargo test` in `src-tauri`, `pnpm test` (vitest) for TS. Never bump versions.
- Svelte edits: use the `svelte` MCP server (list-sections/get-documentation before writing, `svelte-autofixer` until clean).

## Review Focus

1. TCP-open but non-HTTP listener (or TLS-only) must NOT report reachable — pinned by Task 1 test with a canned non-HTTP listener.
2. Adding the same entry twice → no duplicate rules; card rejects the duplicate — Task 4 test.
3. Removing an entry removes exactly its rules, leaving manually-added `host:port` rules intact — Task 4 test.
4. Stripping the `local-offline` trio must not touch cloud domains; `project-only`/`full-dev` creations keep their lists — Task 3 tests.
5. Malformed host input (`http://x:11434/path`, spaces, empty) rejected at profile save — Task 2 test.
6. Black-hole host (no route) fails within ~1s, UI shows ✗ not a hang — Task 1 timeout constant + manual smoke.

---

### Task 1: Rust inference probing module

**Files:**
- Create: `src-tauri/src/inference.rs`
- Modify: `src-tauri/src/lib.rs` (register 3 commands)

**Interfaces:**
- Produces: `probe(host: &str, port: u16) -> ProbeResult { reachable: bool, detail: Option<String> }`; `scan(host: &str, ports: &[u16]) -> Vec<ScanHit { port, reachable, detail }>`; `installed(server_id: &str) -> bool`; Tauri commands `inference_probe_server(host, port)`, `inference_scan_ports(host, ports)`, `inference_is_server_installed(server_id)`.
- `ProbeResult`/`ScanHit` derive Serialize so commands return them directly.

- [ ] **Step 1: Write failing tests** in `inference.rs` `mod tests`:
  - `probe_reports_reachable_for_http_json_server`: spawn `TcpListener::bind("127.0.0.1:0")` in a thread, answer one request with `HTTP/1.1 200 OK\r\nContent-Type: application/json\r\n\r\n{"data":[{"id":"m"}]}`; `probe("127.0.0.1", port)` → `reachable == true`, `detail == Some("1 model")`.
  - `probe_reports_unreachable_for_non_http_listener`: listener that accepts then writes garbage (`\x00\x01\x02`) and closes → `reachable == false`.
  - `probe_reports_unreachable_for_closed_port`: bind, drop listener → `false`.
  - `installed_unknown_server_is_false`: `installed("nope") == false`.
- [ ] **Step 2: Run `cargo test inference` in `src-tauri`** — expect FAIL (module missing).
- [ ] **Step 3: Implement.** `http_get(host, port, path) -> Option<(u16 status, String body)>`: TcpStream `connect_timeout(Duration::from_secs(1))`, write `GET path HTTP/1.1\r\nHost: host:port\r\nAccept: application/json\r\nConnection: close\r\n\r\n`, `read_timeout(2s)`, parse status line + body after `\r\n\r\n`. `probe`: `http_get(..., "/v1/models")` → 2xx → reachable, detail from `data` array length (`"N models"`/`"1 model"`), else None; if that fails, `http_get(..., "/health")` 2xx → reachable, detail None; else unreachable. `scan`: `ports.iter()` cloned into `std::thread::scope`, one `probe` each. `installed`: coarse table — `ollama: ["ollama"]`, `lmstudio: ["lms"]`, `llama.cpp: ["llama-server"]`, `vllm: ["vllm"]`, `jan: ["jan"]`, `splash: ["splash"]`, `tabbyapi: ["tabby-api"]`, `koboldcpp: ["koboldcpp"]`, `localai: ["local-ai"]`, `mlx: ["mlx_lm.server"]`, others `[]`; check each name against each `PATH` dir (macOS also `/Applications/<Name>.app` for lmstudio/jan/gpt4all/splash). Unknown id → false.
- [ ] **Step 4: Register** `inference::inference_probe_server`, `inference::inference_scan_ports`, `inference::inference_is_server_installed` in `lib.rs`; add `mod inference;`.
- [ ] **Step 5: `cargo test` green; commit** `feat: inference server probing module`.

### Task 2: Profile marker field + validation

**Files:**
- Modify: `src-tauri/src/profiles/schema.rs`, `src-tauri/src/profiles/store.rs`
- Test: `src-tauri/src/profiles/store.rs` tests

**Interfaces:**
- Produces: `InferenceServerEntry { server_id: String, host: String, port: u16 }` (Serialize/Deserialize camelCase, `PartialEq`); `AppProfile.inference_servers: Option<Vec<InferenceServerEntry>>` (`#[serde(default, skip_serializing_if = "Option::is_none")]`, doc comment: UI-only marker, rules live in allowedDomains).

- [ ] **Step 1: Write failing tests** (store.rs test mod, following the existing `extra_allowed_domains` test pattern): a profile with entries `[{ollama, localhost, 11434}]` saves and round-trips; entries with `host: ""`, `host: "a b"`, `port: 0`, `port: 70000` are rejected with an error from `save`.
- [ ] **Step 2: Run — expect FAIL.**
- [ ] **Step 3: Implement** struct + field; in `save()` (before `sync_profile_invariants`), validate: `server_id` non-empty, `host` non-empty with no whitespace/control chars, `1..=65535`; error `"Invalid inference server entry"` otherwise.
- [ ] **Step 4: Tests pass; commit** `feat: inferenceServers profile marker`.

### Task 3: Creation-time rule merge + loopback strip

**Files:**
- Modify: `src-tauri/src/profiles/store.rs` (`create_from_preset`), `src-tauri/src/profiles/presets.rs` (helper), `src-tauri/src/profiles/mod.rs` (input struct)
- Test: `src-tauri/src/profiles/store.rs` tests

**Interfaces:**
- Consumes: Task 1 `probe` is NOT used here (merge is pure); Task 2 entry struct.
- Produces: `presets::inference_rules(entry: &InferenceServerEntry) -> Vec<String>` (`["localhost:P", "127.0.0.1:P"]` for loopback hosts, else `[host:P]`); `presets::strip_loopback_rules(network: &mut NetworkConfig)` removes allowed rules whose host is loopback (any port); `CreateProfileInput.inference_servers: Option<Vec<InferenceServerEntry>>`.

- [ ] **Step 1: Write failing tests** (store.rs): create ai-agent + `project-only` with entries `[{ollama, localhost, 11434}, {vllm, 192.168.1.50, 8000}]` → allowedDomains contains `localhost:11434`, `127.0.0.1:11434`, `192.168.1.50:8000` and all three cloud domains; create ai-agent + `local-offline` with one entry `[{lmstudio, localhost, 1234}]` → `localhost:8080` gone, `localhost:1234` present once; create with `inference_servers: None` → preset unchanged.
- [ ] **Step 2: Run — expect FAIL.**
- [ ] **Step 3: Implement** in `create_from_preset` after catalog deltas: if `input.inference_servers` non-empty → `strip_loopback_rules(&mut sandbox.network)` (ai-agent only), push `inference_rules` via `push_unique`, set `profile.inference_servers`.
- [ ] **Step 4: Tests pass; commit** `feat: merge inference rules on profile creation`.

### Task 4: Frontend types, catalog, rule helpers, API wrapper

**Files:**
- Modify: `src/lib/types/profile.ts`
- Create: `src/lib/inference.ts`, `src/lib/inference.test.ts`, `src/lib/api/inference.ts`

**Interfaces:**
- Produces: `InferenceServerEntry { serverId: string; host: string; port: number }` on `AppProfile.inferenceServers?`; `KNOWN_INFERENCE_SERVERS: { id, label, defaultPort, note? }[]` = ollama/11434, lmstudio/1234, llama.cpp/8080 ("llama.cpp / llama-swap"), vllm/8000, sglang/30000, jan/1337, gpt4all/4891, splash/8000 ("Apple Silicon only"), tabbyapi/5000, koboldcpp/5001, localai/8080, tgi/8080, mlx/8080 ("macOS"); `inferenceRules(entry): string[]`; `addInferenceRules(domains, entry): string[]` (deduped copy); `removeInferenceRules(domains, entry): string[]`; `rebuildInferenceDomains(domains, old, next): string[]` (remove old rules, add new); `inferenceApi.probe(host, port)` / `scan(host, ports)` / `installed(serverId)` wrapping the three commands.

- [ ] **Step 1: Write failing tests** (inference.test.ts): rules for loopback vs LAN entry; add dedups an existing identical rule; remove strips only the entry's rules (`["localhost:11434","127.0.0.1:11434","api.openai.com:443"]` + ollama/localhost/11434 → cloud domain remains); rebuild replaces old trio with new entry's rules.
- [ ] **Step 2: Run `pnpm test` — expect FAIL.**
- [ ] **Step 3: Implement** helpers (pure functions; `rebuildInferenceDomains` = remove then add), catalog array, api wrapper.
- [ ] **Step 4: Tests pass; commit** `feat: inference frontend helpers and catalog`.

### Task 5: Shared InferenceServersCard component

**Files:**
- Create: `src/lib/components/InferenceServersCard.svelte`

**Interfaces:**
- Consumes: Task 4 catalog/helpers/API.
- Produces: `Props { entries: InferenceServerEntry[]; onChange: (next: InferenceServerEntry[]) => void }`. Parent owns persistence; card owns UI state and probing.

Behavior (use svelte MCP docs before writing; autofixer until clean):
- [ ] List entries: label · host:port + live status badge (probe on mount/change, ✓/✗/pending).
- [ ] "Add inference server": type picker (catalog + "Custom server…"); host field prefilled `localhost` for known types, editable; port prefilled `defaultPort`. Duplicate (same serverId+host+port) rejected with inline error.
- [ ] On add: probe → ✓ confirmation badge; ✗ → show: `inferenceApi.scan("127.0.0.1", candidatePorts)` hits ("Found <server> on :P — use it?" button), `installed(serverId)` → "installed, but the server isn't running" hint, and keep host/port editable for a network instance. Candidate ports = union of catalog defaultPorts + current entry port.
- [ ] Edit (host/port change → re-probe) and Remove per entry; `onChange` emits the new array.
- [ ] One-line hint under the host field: on WSL2, a server running on the Windows host needs that machine's IP unless mirrored networking is on.

- [ ] Step: implement, `pnpm check` clean, svelte-autofixer clean; commit `feat: inference servers card component`.

### Task 6: Wizard integration (Protection step)

**Files:**
- Modify: `src/lib/components/wizard/AddAppWizard.svelte`

**Interfaces:** Consumes Task 5 card, Task 4 types.
- [ ] Add `inferenceEntries = $state<InferenceServerEntry[]>([])`; render `<InferenceServersCard>` inside the Protection step Card when `selectedCategory === 'ai-agent'` (above presets); pass `entries`/`onChange`.
- [ ] `createProfile()` sends `inferenceServers: inferenceEntries.length ? inferenceEntries : undefined`.
- [ ] Reset entries when category changes away from ai-agent.
- [ ] Step: implement, `pnpm check` clean, autofixer clean; commit `feat: inference picker in wizard protection step`.

### Task 7: Network tab card (post-wizard management)

**Files:**
- Modify: `src/lib/components/tabs/NetworkTab.svelte`

**Interfaces:** Consumes Task 5 card, Task 4 helpers.
- [ ] When `profile.category === 'ai-agent'`, render the card in a "Inference servers" Card (above the Network card): `onChange(next)` → clone profile, `next.sandbox.network.allowedDomains = rebuildInferenceDomains(profile.sandbox.network.allowedDomains, profile.inferenceServers ?? [], next)`, set `profile.inferenceServers` (delete when empty), `persist(next)`.
- [ ] Step: implement, `pnpm check` clean, autofixer clean; commit `feat: inference servers card in network tab`.

### Task 8: Docs + full verification

**Files:**
- Modify: `docs/profiles.md`

- [ ] One paragraph: `inferenceServers` UI-only marker, rules in allowedDomains, where it's managed. Preset count unchanged.
- [ ] Run `cargo test`, `pnpm test`, `pnpm check`; manual smoke: launch app, add ai-agent profile, probe a live server (strata at 10.0.0.205:8080) and a dead port; confirm Network-tab edit + removal work.
- [ ] Commit `docs: inference server selection`.