# Duplicate Profile Guard Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Block creation of a second sandbox profile for an application that already has one.

**Architecture:** Profiles gain an optional `appId` identity field. `create_from_preset` scans existing profiles and rejects when the `appId` matches or the command basenames match (case-insensitive) — the basename check also covers profiles created before the field existed. The wizard passes `appId: catalogHit?.id ?? selectedDesktopId ?? null`; backend errors surface via the wizard's existing `submitError`.

**Tech Stack:** Rust (Tauri v2, rusqlite-free profile store), Svelte 5 + TypeScript, vitest/svelte-check.

**Spec:** `docs/superpowers/specs/2026-12-18-duplicate-profile-guard-design.md`

## Global Constraints

- `schema_version` stays `1` — `appId` is optional; existing profile JSON must keep deserializing.
- No version bumps, no tags, no releases.
- Exact error string: `A sandbox for "<existing name>" already exists (profile "<existing id>"). Edit it instead of creating a new one.`
- Only duplicate *configs* are blocked; duplicate launches/sessions of one profile remain allowed.

## Review Focus

- Legacy profile (no `appId`) + new creation with same command → blocked; pinned by `test_create_rejects_legacy_duplicate_by_basename_case_insensitive` (also asserts an explicit-id variant is blocked via the same path).
- Command case/whitespace variation (`FIREFOX` vs `firefox`, trailing `/`) → blocked; same test pins case-insensitivity.
- Same catalog app reached via a different binary → blocked by `appId`; pinned by `test_create_rejects_duplicate_app_id`.
- Over-blocking: distinct apps whose names slug identically but commands differ → allowed with `-2` suffix; pinned by `test_same_slug_distinct_apps_get_suffix_not_blocked`.
- Profile files on disk without the `appId` key → deserialize during the guard scan; pinned by the legacy test (its profile is stored without `appId`).

---

### Task 1: Rust — `appId` field, duplicate guard, tests, docs line

**Files:**
- Modify: `src-tauri/src/profiles/schema.rs` (add `app_id` to `AppProfile`)
- Modify: `src-tauri/src/profiles/store.rs` (add `app_id` to `CreateProfileInput`, guard + tests)
- Modify: `docs/profiles.md` (one line on the rule)

**Interfaces:**
- Consumes: existing `ProfileStore::{list, create_from_preset}`, `make_input` test helper.
- Produces: `AppProfile.app_id: Option<String>` (serde camelCase `appId`, `skip_serializing_if` none); `CreateProfileInput.app_id: Option<String>` (`#[serde(default)]`).

- [ ] **Step 1: Write the failing tests** in `store.rs` tests module.

```rust
#[test]
fn test_create_rejects_duplicate_app_id() {
    let tmp = TempStoreDir::new("dup-appid");
    let store = tmp.store();
    let mut first = make_input("Firefox");
    first.app_id = Some("firefox".to_string());
    store.create_from_preset(first, None).expect("first");
    let mut second = make_input("Firefox Nightly");
    second.app_id = Some("firefox".to_string());
    second.command = "/usr/bin/firefox-nightly".to_string();
    let err = store.create_from_preset(second, None).expect_err("duplicate app_id must be rejected");
    assert!(err.contains("already exists"));
}

#[test]
fn test_create_rejects_legacy_duplicate_by_basename_case_insensitive() {
    let tmp = TempStoreDir::new("dup-base");
    let store = tmp.store();
    let mut legacy = make_input("Firefox");
    legacy.command = "/usr/bin/firefox".to_string();
    store.create_from_preset(legacy, None).expect("legacy");
    let mut next = make_input("Firefox");
    next.command = "FIREFOX".to_string();
    let err = store.create_from_preset(next, None).expect_err("basename duplicate must be rejected");
    assert!(err.contains("already exists"));
    let mut explicit = make_input("Firefox");
    explicit.id = Some("firefox-2".to_string());
    explicit.command = "/usr/bin/firefox".to_string();
    assert!(store.create_from_preset(explicit, None).is_err());
}

#[test]
fn test_create_allows_distinct_apps() {
    let tmp = TempStoreDir::new("distinct");
    let store = tmp.store();
    let mut a = make_input("Audacity");
    a.command = "/usr/bin/audacity".to_string();
    a.app_id = Some("audacity".to_string());
    store.create_from_preset(a, None).expect("first");
    let mut b = make_input("Zed");
    b.command = "/usr/bin/zed".to_string();
    b.app_id = Some("zed".to_string());
    store.create_from_preset(b, None).expect("second distinct app");
}

#[test]
fn test_same_slug_distinct_apps_get_suffix_not_blocked() {
    let tmp = TempStoreDir::new("slug-suffix");
    let store = tmp.store();
    let mut a = make_input("Foo Bar");
    a.command = "/usr/bin/foo".to_string();
    store.create_from_preset(a, None).expect("first");
    let mut b = make_input("Foo-Bar");
    b.command = "/usr/bin/foobar".to_string();
    let second = store.create_from_preset(b, None).expect("distinct command must not be blocked");
    assert_eq!(second.id, "foo-bar-2");
}
```

Also **delete `test_unique_id_deduplication`** — it asserts three same-name profiles succeed, which the new rule forbids; `test_same_slug_distinct_apps_get_suffix_not_blocked` keeps the suffix behavior for genuinely distinct apps.

- [ ] **Step 2: Run tests to verify they fail**

Run: `cargo test --manifest-path src-tauri/Cargo.toml profiles::store`
Expected: compile failure — `app_id` field does not exist yet.

- [ ] **Step 3: Implement**

`schema.rs`, in `AppProfile` after `icon`:

```rust
#[serde(default, skip_serializing_if = "Option::is_none")]
pub app_id: Option<String>,
```

`store.rs`, in `CreateProfileInput`:

```rust
/// App identity (catalog id or discovered app id) for one-profile-per-app enforcement.
#[serde(default)]
pub app_id: Option<String>,
```

`store.rs` helpers + guard. Basename helper (mirrors TS `commandBasename`: trim, strip trailing `/`, last segment, lowercase):

```rust
fn command_basename(cmd: &str) -> String {
    let trimmed = cmd.trim().trim_end_matches('/');
    trimmed.rsplit('/').next().unwrap_or(trimmed).to_lowercase()
}
```

`find_duplicate_app(&self, app_id: Option<&str>, command: &str) -> Result<Option<AppProfile>, String>`: iterate `self.list()?`; return the profile when `app_id` matches `profile.app_id` (both `Some`, equal) or when basenames of `command` and `profile.target.command` are equal and non-empty.

In `create_from_preset`, after name/command validation and **before** id assignment:

```rust
if let Some(existing) = self.find_duplicate_app(input.app_id.as_deref(), &command)? {
    return Err(format!(
        "A sandbox for \"{}\" already exists (profile \"{}\"). Edit it instead of creating a new one.",
        existing.name, existing.id
    ));
}
```

`docs/profiles.md`: one line — one profile per application; creation is rejected when an existing profile shares the app identity (`appId`) or command basename.

- [ ] **Step 4: Run tests to verify they pass**

Run: `cargo test --manifest-path src-tauri/Cargo.toml profiles::store`
Expected: all pass (including the sidecar zod test, unchanged).

- [ ] **Step 5: Commit**

```bash
git add src-tauri/src/profiles/schema.rs src-tauri/src/profiles/store.rs docs/profiles.md
git commit -m "feat: reject duplicate sandbox profiles per application"
```

---

### Task 2: Frontend — types + wizard `appId`

**Files:**
- Modify: `src/lib/types/profile.ts`
- Modify: `src/lib/components/wizard/AddAppWizard.svelte`

**Interfaces:**
- Consumes: Task 1's `appId` on both Rust structs (camelCase at the invoke boundary).
- Produces: `AppProfile.appId?: string | null`, `CreateProfileInput.appId?: string | null`.

- [ ] **Step 1: Add `appId?: string | null;` to `AppProfile` and `CreateProfileInput` in `src/lib/types/profile.ts`.**

- [ ] **Step 2: In `AddAppWizard.svelte` `createProfile()`, add to the `createFromPreset` object:**

```ts
appId: catalogHit?.id ?? selectedDesktopId ?? null,
```

(`selectedDesktopId` is existing `string | null` state; catalog hit id is the canonical identity.) After editing, run the Svelte MCP autofixer on the file and resolve any findings.

- [ ] **Step 3: Verify**

Run: `pnpm check && pnpm test`
Expected: svelte-check clean, vitest passes (no frontend test asserts this prop; change is type-level).

- [ ] **Step 4: Commit**

```bash
git add src/lib/types/profile.ts src/lib/components/wizard/AddAppWizard.svelte
git commit -m "feat: pass app identity when creating profiles"
```