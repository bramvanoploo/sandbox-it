# App Own Data Dirs Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Write-allow an app's own folders automatically (derived at creation, granted on first denial) and tell the user exactly what was allowed.

**Architecture:** Three layers. `derive_own_data_dirs` gains a `~/.<name>` form so creation-time derivation covers home dot-dirs; `handle_sidecar_line` grants a denied direct child of `$HOME` that matches the app's name, creating it first because the runtime skips non-existent write paths; the UI reports both cases without asking.

**Tech Stack:** Rust (Tauri v2 backend), Svelte 5 runes + TypeScript (frontend), vitest.

**Spec:** `docs/superpowers/specs/2026-12-27-app-own-data-dirs-design.md`

## Global Constraints

- No new dependencies. Rust std + existing crates only.
- Never auto-allow a path that is not a direct child of `$HOME` whose name matches the app (name or binary identity), case-insensitively, and is not sensitive.
- Sensitive names, compared case-insensitively: `ssh`, `aws`, `gnupg`, `kube`, `config`, `local`, `var`, `cache`.
- Grants go through `ownDataDirs` so preset switches re-merge them (`merge_own_data_dirs`).
- No version bumps.

## Review Focus

- A denied path that is a *parent* of the app's dir (e.g. `~/.config`) must not be auto-allowed — granting it would open the whole config tree. Pinned by Task 2's nested-path assertion.
- An app whose name collides with a sensitive dir (`ssh`) must never win back `~/.ssh`. Pinned by Task 1 and Task 2.
- The same violation arrives many times per session; only one grant, one dialog, one activity entry. Pinned by Task 2's changed-flag assertion.
- A denied path containing `..`, a glob, or nothing under `$HOME` must be rejected. Pinned by Task 2's rejection assertions.
- The folder may not exist yet on a first run; the grant must still apply because we create it. Pinned by Task 2's non-existent-dir assertion.

---

### Task 1: Derive the `~/.<name>` form

**Files:**
- Modify: `src-tauri/src/profiles/store.rs` (`derive_own_data_dirs`, the two `own_data_dirs.is_empty()` backfill guards)
- Test: `src-tauri/src/profiles/store.rs` (inline `#[cfg(test)]` mod)

**Interfaces:**
- Consumes: nothing.
- Produces: `derive_own_data_dirs(name, command, app_id, home) -> Vec<String>` now also returns `~/.<name>` entries. `const SENSITIVE_HOME_NAMES: &[&str]` used by Task 2.

- [ ] **Step 1: Write the failing test**

```rust
#[test]
fn test_derive_own_data_dirs_includes_home_dot_form() {
    let unique = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
    let root = std::env::temp_dir().join(format!("sandbox-it-dotdir-{unique}"));
    fs::create_dir_all(root.join(".TestApp")).unwrap();
    fs::create_dir_all(root.join(".ssh")).unwrap();

    let derived = derive_own_data_dirs("TestApp", "/usr/bin/testapp", None, &root);
    assert!(derived.contains(&"~/.TestApp".to_string()));

    // A name that collides with a sensitive dir must never be derived.
    assert!(!derive_own_data_dirs("Ssh", "/usr/bin/ssh", None, &root)
        .contains(&"~/.ssh".to_string()));
    let _ = fs::remove_dir_all(&root);
}
```

- [ ] **Step 2: Run test to verify it fails**

Run: `cd src-tauri && cargo test test_derive_own_data_dirs_includes_home_dot_form`
Expected: FAIL — `~/.TestApp` missing from `derived`.

- [ ] **Step 3: Implement**

In `derive_own_data_dirs`, add `const SENSITIVE_HOME_NAMES: &[&str] = &["ssh", "aws", "gnupg", "kube", "config", "local", "var", "cache"];` at module level, skip a candidate name when it matches one case-insensitively, and extend the relative-path loop to `[format!(".{n}"), format!(".config/{n}"), format!(".local/share/{n}")]`. Existence checking and `is_safe_path_component` stay as they are.

Replace both `if profile.own_data_dirs.is_empty() { backfill_own_data_dirs(profile); }` guards with an unconditional `backfill_own_data_dirs(profile);` (it already de-duplicates) so an existing profile with a catalog-supplied dir still picks up new forms.

- [ ] **Step 4: Run test to verify it passes**

Run: `cd src-tauri && cargo test profiles::store`
Expected: PASS, including `test_derive_own_data_dirs_existence_checked` and `test_apply_preset_backfills_legacy_identity_dirs`.

- [ ] **Step 5: Commit**

```bash
git add src-tauri/src/profiles/store.rs
git commit -m "feat(profiles): derive ~/<name> dot-dir as an own data dir"
```

---

### Task 2: Auto-allow a denied home dir on first violation

**Files:**
- Modify: `src-tauri/src/sessions.rs` (`handle_sidecar_line`, new `auto_allow_own_home_dir`, new `OwnDirAllowed` payload)
- Test: `src-tauri/src/sessions.rs` (inline `#[cfg(test)]` mod)

**Interfaces:**
- Consumes: `SENSITIVE_HOME_NAMES` (Task 1), `grant_blocked_path_on_profile` (existing, `sessions.rs:1494`), `command_identity` (existing, `profiles/store.rs:144`, re-export or duplicate as needed), `resolve_seccomp_path`.
- Produces: `fn app_home_dir_candidate(path: &str, home: &Path, names: &[String]) -> Option<String>` returning the `~/…` display form; `#[derive(Serialize, Clone)] #[serde(rename_all = "camelCase")] struct OwnDirAllowed { profile_id, app_name, path }` emitted on `sandbox-it://own-dir-allowed`.
- Requires: `SENSITIVE_HOME_NAMES` and `command_identity` marked `pub(crate)` in `src-tauri/src/profiles/store.rs` so `sessions.rs` can use them.

- [ ] **Step 1: Write the failing tests**

```rust
#[test]
fn test_app_home_dir_candidate_matches_only_app_named_home_dirs() {
    let home = Path::new("/home/u");
    let names = vec!["pi-desktop".to_string()];
    assert_eq!(app_home_dir_candidate("/home/u/.pi-desktop", home, &names), Some("~/.pi-desktop".to_string()));
    // Case-insensitive, and a dir that does not exist yet is still a candidate.
    assert_eq!(app_home_dir_candidate("/home/u/.Pi-Desktop", home, &names), Some("~/.Pi-Desktop".to_string()));
    // Nested, sibling, unrelated, sensitive, traversal and glob forms are rejected.
    for p in ["/home/u/.config/pi-desktop", "/home/u/other", "/home/u/.ssh", "/home/u/../etc", "/home/u/.pi*"] {
        assert_eq!(app_home_dir_candidate(p, home, &names), None);
    }
}
```

- [ ] **Step 2: Run tests to verify they fail**

Run: `cd src-tauri && cargo test test_app_home_dir_candidate`
Expected: FAIL — function not found.

- [ ] **Step 3: Implement `app_home_dir_candidate`**

Pure function: require the path to be under `home` with exactly one remaining component, reject components containing `..`, `*`, `?`, `[`, `]`, `{`, `}`, and sensitive names, then compare case-insensitively against `names`. Return `format!("~/{}", component)` on a match.

- [ ] **Step 4: Run tests to verify they pass**

Run: `cd src-tauri && cargo test test_app_home_dir_candidate`
Expected: PASS.

- [ ] **Step 5: Wire the grant into `handle_sidecar_line`**

After the activity entry is pushed and emitted, when `pushed.kind == ActivityKind::Files && !pushed.read_blocked && pushed.outcome == ActivityOutcome::Blocked`, call `self.auto_allow_own_home_dir(app, &pushed)`.

`auto_allow_own_home_dir` reads `runtime_profile` from the session map, computes the candidate from the profile name and `command_identity(&profile.target.command)`, returns on `None`, then:
1. `fs::create_dir_all(home.join(candidate.strip_prefix("~/").unwrap()))` — the runtime skips non-existent write paths.
2. `store.update(profile_id, seccomp.as_deref(), |p| { let changed = grant_blocked_path_on_profile(p, &candidate, PathGrant::Write)?; … })`, capturing `changed` in an outer flag and ignoring the `Err` (an explicit deny must win).
3. When `changed`, emit `sandbox-it://own-dir-allowed` with `OwnDirAllowed { profile_id, app_name, path }` and record an `ActivityOutcome::Info` entry via `record_synthetic_activity` with target = the candidate and reason `"Allowed automatically — the app's own data folder"`.

- [ ] **Step 6: Run the full backend suite**

Run: `cd src-tauri && cargo test`
Expected: PASS.

- [ ] **Step 7: Commit**

```bash
git add src-tauri/src/sessions.rs
git commit -m "feat(sessions): auto-allow an app's own home dir on first denial"
```

---

### Task 3: Summarize auto-applied folders at creation

**Files:**
- Modify: `src/lib/components/wizard/AddAppWizard.svelte`

**Interfaces:**
- Consumes: `profile.ownDataDirs` from `profilesApi.createFromPreset` (existing).
- Produces: nothing for later tasks.

- [ ] **Step 1: Add the summary branch**

Add `let createdProfile = $state<AppProfile | null>(null);` and change `createProfile` so that when the created profile has a non-empty `ownDataDirs` it sets `createdProfile = profile` instead of calling `onCreated`.

Add a new first template branch `{#if createdProfile}` before `{#if step === 1}`, rendering a Card that lists `createdProfile.ownDataDirs` as monospace lines under "Its own folders (read + write)" with one sentence that these belong to the app and stay allowed across preset switches, and a single **Done** button calling `onCreated(createdProfile)`. No second dialog, no Back button.

- [ ] **Step 2: Verify**

Run: `npm run check`
Expected: no new errors.

- [ ] **Step 3: Commit**

```bash
git add src/lib/components/wizard/AddAppWizard.svelte
git commit -m "feat(wizard): summarize auto-applied own folders on create"
```

---

### Task 4: Notify on a post-creation change

**Files:**
- Create: `src/lib/components/OwnDirAllowedModal.svelte`
- Modify: `src/lib/api/sessions.ts`, `src/lib/types/session.ts`, `src/App.svelte`
- Test: `src/lib/api/wrappers.test.ts`

**Interfaces:**
- Consumes: event `sandbox-it://own-dir-allowed`, payload `OwnDirAllowed { profileId, appName, path }` (Task 2).
- Produces: `sessionsApi.onOwnDirAllowed(cb: (payload: OwnDirAllowed) => void): Promise<UnlistenFn>`.

- [ ] **Step 1: Write the failing test**

```ts
it('onOwnDirAllowed listens for the auto-allow event', async () => {
  const cb = vi.fn();
  await sessionsApi.onOwnDirAllowed(cb);
  expect(listen).toHaveBeenLastCalledWith('sandbox-it://own-dir-allowed', expect.any(Function));
});
```

- [ ] **Step 2: Run test to verify it fails**

Run: `npx vitest run src/lib/api/wrappers.test.ts`
Expected: FAIL — `onOwnDirAllowed` is not a function.

- [ ] **Step 3: Implement the wrapper, type and modal**

Add the `OwnDirAllowed` type to `src/lib/types/session.ts` (camelCase fields), the `onOwnDirAllowed` wrapper next to `onActivityBatch` in `src/lib/api/sessions.ts`, and `OwnDirAllowedModal.svelte` modelled on `LaunchConflictModal.svelte`: same overlay/Card structure, title "Sandbox settings updated", body naming the folder and stating it is the app's own data folder and stays allowed across preset switches, one **Got it** button.

In `App.svelte`, add `ownDirAllowed = $state<OwnDirAllowed | null>(null)`, register the listener in the existing `onMount` block, and render the modal beside `LaunchConflictModal`.

- [ ] **Step 4: Run tests and type check**

Run: `npx vitest run src/lib/api/wrappers.test.ts && npm run check`
Expected: PASS, no new type errors.

- [ ] **Step 5: Commit**

```bash
git add src/lib/components/OwnDirAllowedModal.svelte src/lib/api/sessions.ts src/lib/types/session.ts src/App.svelte src/lib/api/wrappers.test.ts
git commit -m "feat(ui): notify when a sandbox setting is auto-updated"
```