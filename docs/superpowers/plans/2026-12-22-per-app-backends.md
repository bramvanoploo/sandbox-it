# Per-app declared backends — Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:executing-plans (native — strata provider forbids subagents on the session model) to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Apps launch declared backends inside their sandbox from the first launch; the mid-run escape/containment flow and its message are removed.

**Architecture:** Profile gains `backends: [{name, command}]`. `launch_sandboxed` routes profiles with declared backends through the existing containment wrapper (backend + app in one sandbox, `allowLocalBinding` on macOS). Escape detection, the banner, one-click containment, and their frontend are deleted; `escape.rs` shrinks to process-tree helpers and becomes `proc_tree.rs`.

**Tech Stack:** Rust (Tauri 2 backend, serde), Svelte 5 + TS frontend, cargo test + vitest.

**Spec:** `docs/superpowers/specs/2026-12-22-per-app-backends-design.md`

## Global Constraints

- No version bumps, no tags, no releases.
- Never stage `src-tauri/binaries` (untracked symlinks); sidecar is `srt-sidecar-x86_64-apple-darwin`.
- Tests: `cargo test --manifest-path src-tauri/Cargo.toml` (backend), `pnpm vitest run` (frontend, from repo root).
- Stored profile is never mutated at launch; runtime-only writes for wrapper launches.
- Worktree commits reach the running app only after ff-merge into `development` in `/Users/bram/Projects/sandbox-it` (do this at the very end, local only).

## Review Focus

- Declared backend argv containing spaces/quotes → wrapper must quote each arg (pinned: Task 2 `render_contain_script` test).
- Profiles saved before this change have no `backends` key → must deserialize to empty, not error (pinned: Task 1 schema test).
- Launching a profile with declared backends while a session is already running → "already running" guard fires before the wrapper is written (existing reservation in `launch_sandboxed_with_target`; Task 2 keeps order).
- macOS wrapper launch without `allowLocalBinding` → backend can't bind loopback (Task 2 sets it; existing `write_runtime_only` test at `profiles/store.rs:1563` pins the runtime json).
- Removing all declared backends after a wrapper launch leaves a stale `runtime/<id>.contain.sh` — unused, harmless; acceptable, no test.

---

### Task 1: Schema — `backends` on AppProfile

**Files:**
- Modify: `src-tauri/src/profiles/schema.rs`
- Modify: `src/lib/types/profile.ts`
- Modify: `docs/profiles.md`
- Test: `src-tauri/src/profiles/schema.rs` (tests mod)

**Interfaces:**
- Produces: `BackendDecl { name: String, command: Vec<String> }` (Rust) / `BackendDecl { name: string; command: string[] }` (TS); `AppProfile.backends: Vec<BackendDecl>` / `backends?: BackendDecl[]`.

- [ ] **Step 1: Write the failing test** — in `schema.rs` tests mod:

```rust
#[test]
fn backends_round_trip_and_default_empty() {
    let json = r#"{"schemaVersion":1,"id":"x","name":"X","appType":"gui","category":"web-browser","presetId":"p","target":{"command":"c","parameters":[],"args":[],"chromiumProxyHint":false},"launcher":{"installed":false},"prompts":{"enabled":false,"network":false,"filesystem":false,"mutedNetwork":[],"mutedFilesystem":[],"alwaysAllowedNetwork":[],"alwaysAllowedFilesystem":[]},"sandbox":{"network":{"allowedDomains":[],"deniedDomains":[]},"filesystem":{"denyRead":[],"allowWrite":[]}},"backends":[{"name":"relay","command":["browse","serve"]}]}"#;
    let p: AppProfile = serde_json::from_str(json).unwrap();
    assert_eq!(p.backends.len(), 1);
    assert_eq!(p.backends[0].command, vec!["browse", "serve"]);
    // Old profiles without the key deserialize to empty.
    let old = serde_json::to_value(&p).unwrap();
    let mut old_val = old.clone();
    old_val.as_object_mut().unwrap().remove("backends");
    let p2: AppProfile = serde_json::from_value(old_val).unwrap();
    assert!(p2.backends.is_empty());
}
```

(Use the repo's existing profile-fixture style in the tests mod if one exists; adjust the JSON to a valid `AppProfile`.)

- [ ] **Step 2: Run to verify it fails** — `cargo test --manifest-path src-tauri/Cargo.toml backends_round_trip` → FAIL (no `backends` field).
- [ ] **Step 3: Implement** — add `BackendDecl` struct (camelCase, derive Debug/Clone/Serialize/Deserialize/PartialEq/Eq) and `pub backends: Vec<BackendDecl>` with `#[serde(default, skip_serializing_if = "Vec::is_empty")]` to `AppProfile` (after `inference_servers`). Mirror `BackendDecl` + `backends?: BackendDecl[]` in `src/lib/types/profile.ts`. Document the field in `docs/profiles.md`.
- [ ] **Step 4: Run to verify it passes** — `cargo test --manifest-path src-tauri/Cargo.toml backends_round_trip` → PASS.
- [ ] **Step 5: Commit** — `git add src-tauri/src/profiles/schema.rs src/lib/types/profile.ts docs/profiles.md && git commit -m "feat: profile backends declaration (schema)"`

---

### Task 2: Launch declared backends through the wrapper

**Files:**
- Modify: `src-tauri/src/sessions.rs` (receive moved wrapper machinery + launch branch)
- Modify: `src-tauri/src/escape.rs` (remove moved items; `contain_backend` calls the moved renderer)
- Test: `src-tauri/src/sessions.rs` (tests mod)

**Interfaces:**
- Consumes: `BackendDecl` (Task 1).
- Produces: `sessions::render_contain_script(backends: &[BackendSpec], ports: &[u16], frontend_command: &str, frontend_args: &[String], chromium_proxy_hint: bool, network_disabled: bool) -> String`; `sessions::BackendSpec = (Vec<String>, Option<PathBuf>)`; `sessions::declared_backend_specs(&[BackendDecl]) -> Vec<BackendSpec>`; `sessions::write_wrapper_script(path: &Path, script: &str) -> std::io::Result<()>`.

- [ ] **Step 1: Move** `shell_quote`, `BackendSpec`, `render_contain_script` from `escape.rs` to `sessions.rs` (make `pub`). Inside `render_contain_script`, the calls to `crate::sessions::needs_chromium_proxy_hint` / `macos_proxy_exec_lines` / `chromium_proxy_hint_arg` become plain `needs_chromium_proxy_hint` etc. (same module). Move the two wrapper tests (`wrapper_script_quotes_and_execs`, `wrapper_script_skips_hint_when_unwanted`) to the sessions tests mod. Update `contain_backend` in `escape.rs` to call `crate::sessions::render_contain_script`.
- [ ] **Step 2: Write failing tests** — in sessions tests mod:

```rust
#[test]
fn declared_backend_specs_maps_command() {
    let decls = vec![BackendDecl { name: "relay".into(), command: vec!["browse".into(), "serve".into()] }];
    let specs = declared_backend_specs(&decls);
    assert_eq!(specs, vec![(vec!["browse".to_string(), "serve".to_string()], None)]);
}
```

Plus a `write_wrapper_script` test asserting the file exists and (on unix) mode is `0o700`.

- [ ] **Step 3: Run to verify they fail** — `cargo test --manifest-path src-tauri/Cargo.toml declared_backend_specs` → FAIL.
- [ ] **Step 4: Implement** — add `declared_backend_specs` and `write_wrapper_script` (the 0700 atomic write lifted from `contain_backend`) to `sessions.rs`. Rewrite `launch_sandboxed`:

```rust
pub fn launch_sandboxed(&self, app: &AppHandle, profile: AppProfile) -> Result<SessionSummary, String> {
    if profile.backends.is_empty() {
        return self.launch_sandboxed_with_target(app, profile, None);
    }
    let backends = declared_backend_specs(&profile.backends);
    let script = render_contain_script(&backends, &[], &profile.target.command,
        &profile.target.args, profile.target.chromium_proxy_hint,
        profile.sandbox.network.disabled == Some(true));
    let script_path = crate::paths::runtime_configs_dir()?.join(format!("{}.contain.sh", profile.id));
    write_wrapper_script(&script_path, &script).map_err(|e| e.to_string())?;
    let mut launch_profile = profile.clone();
    #[cfg(target_os = "macos")]
    { launch_profile.sandbox.network.allow_local_binding = Some(true); }
    self.launch_sandboxed_with_target(app, launch_profile,
        Some((script_path.display().to_string(), Vec::new())))
}
```

Keep the reservation/already-running check in `launch_sandboxed_with_target` (it runs before the wrapper is written only if launch fails after — acceptable; the guard fires on the second call).

- [ ] **Step 5: Run all tests** — `cargo test --manifest-path src-tauri/Cargo.toml` → PASS (baseline 179 ± moves).
- [ ] **Step 6: Commit** — `git add src-tauri/src/sessions.rs src-tauri/src/escape.rs && git commit -m "feat: launch declared backends inside the sandbox via wrapper"`

---

### Task 3: Delete escape detection/containment; `escape.rs` → `proc_tree.rs`

**Files:**
- Rename: `src-tauri/src/escape.rs` → `src-tauri/src/proc_tree.rs`
- Modify: `src-tauri/src/lib.rs` (mod + command registrations)
- Modify: `src-tauri/src/tray.rs`, `src-tauri/src/sessions.rs` (`crate::escape::` → `crate::proc_tree::`)
- Test: remaining tests in `proc_tree.rs`

**Interfaces:**
- Keeps: `parentage`, `children_of`, `descendants`, `ps_process_table`, `comm_of`, `parse_ps_pid_ppid_comm` (+ their helpers).
- Removes: `EscapeHit`, `TcpRow`, `decode_addr_port`, `is_loopback`, `parse_tcp_table`, `socket_inode`, `detect`, `detect_sorted` (both cfg variants), `parse_lsof_*`, `parse_launchctl_list`, `cmdline_args` (linux), `cmdline_args_macos`, `cwd_macos`, `launchd_agent_plist`, `is_keepalive_plist`, `stop_external` (both), `restore_external`, `ExternalStop`, `fail_containment`, `verify_contained`, `detect_backend_escape`, `contain_backend`, `list_sandbox_processes`, `systemd_unit`, `PROXY_PORTS`, and `session_pid` **if** not used outside escape (grep first).

- [ ] **Step 1: Grep** `session_pid` and each removal candidate for external users; keep anything still referenced.
- [ ] **Step 2: `git mv escape.rs proc_tree.rs`**; strip it to process-tree helpers + tests `descendants_walks_the_tree`, `descendants_survives_a_cycle`, `test_parse_ps_pid_ppid_comm_preserves_spaces_in_paths`. Rewrite the module doc to describe process-tree helpers.
- [ ] **Step 3: Update `lib.rs`** — `mod proc_tree;` and remove `escape::detect_backend_escape`, `escape::list_sandbox_processes`, `escape::contain_backend` from `generate_handler!`. Update `crate::escape::` → `crate::proc_tree::` in `tray.rs` and `sessions.rs`.
- [ ] **Step 4: Run tests** — `cargo test --manifest-path src-tauri/Cargo.toml` → PASS; `cargo build` clean (no dead-code warnings).
- [ ] **Step 5: Commit** — `git add -A src-tauri/src && git commit -m "refactor: remove escape detection/containment; keep process-tree helpers"`

---

### Task 4: Frontend — remove escape UI, add Backends card

**Files:**
- Delete: `src/lib/api/escape.ts`
- Modify: `src/lib/components/tabs/OverviewTab.svelte`

**Interfaces:**
- Consumes: `BackendDecl` (Task 1), `profilesApi.saveProfile` (existing).

- [ ] **Step 1: Remove escape UI** — delete `src/lib/api/escape.ts`. In `OverviewTab.svelte` remove: the `escapeApi`/`EscapeHit`/`SandboxProcess` import; state `escapeHits`, `sandboxProcesses`, `containConfirm`, `containBusy`, `containError`, `containAttempted`, `containMessage`, `containedOnce`; the `contain` function; the polling `$effect`; the reset lines for those state vars in the profile.id effect; the banner block; the `containMessage` paragraph; the "Running inside this sandbox" inventory card. Drop now-unused imports (`AlertTriangle` only if unused elsewhere).
- [ ] **Step 2: Add Backends card** — after the summary card grid: a `Card` titled "Backends" listing `profile.backends` (name + `command.join(' ')`, each with a remove button), plus an add row (name `Input`, command `Input`, Add `Button`). On change: `const saved = await profilesApi.saveProfile({ ...profile, backends }); onUpdated(saved);`. Command input → `value.trim().split(/\s+/).filter(Boolean)`; display → `command.join(' ')`. Always visible (not expert-gated).
- [ ] **Step 3: Svelte autofixer** — run the svelte MCP `svelte-autofixer` on `OverviewTab.svelte` until no issues.
- [ ] **Step 4: Tests** — `pnpm vitest run` → PASS; `pnpm build` (or `svelte-check`) clean.
- [ ] **Step 5: Commit** — `git add src/lib && git commit -m "feat: Backends card; remove escape banner/inventory"`

---

### Task 5: Docs

**Files:**
- Modify: `docs/architecture.md`, `docs/usage.md`, `docs/superpowers/specs/2026-12-19-backend-escape-design.md`

- [ ] **Step 1:** `architecture.md` — replace the `escape.rs` line with a `proc_tree.rs` line (process-tree helpers for the single-instance guard) and note declared backends launch via the wrapper in `sessions.rs`. Keep the `runtime/<profile-id>.contain.sh` line.
- [ ] **Step 2:** `usage.md` — replace the "Backend escape detection & containment" bullet with: profiles declare backends that launch inside the sandbox at launch time; no mid-run message.
- [ ] **Step 3:** Add a one-line "Superseded by 2026-12-22-per-app-backends-design.md" note at the top of the 2026-12-19 spec.
- [ ] **Step 4: Commit** — `git add docs && git commit -m "docs: declared backends replace escape detection"`

---

## Final verification (after Task 5)

- `cargo test --manifest-path src-tauri/Cargo.toml` + `pnpm vitest run` green.
- ff-merge `feat/per-app-tray-icons` into `development` in `/Users/bram/Projects/sandbox-it` (local only); confirm tauri dev rebuilds.
- User declares `browse serve` in Chrome's Backends card and launches: relay inside sandbox from the first launch, no banner.
