# Duplicate profile guard — design

Date: 2026-12-18
Status: approved in conversation (Bram: "Do apply the duplicate application sandboxes part").

## Intent & why

One sandbox configuration per application. If an app already has a profile, the user must not be able to create a second one for it. Today `create_from_preset` happily auto-suffixes duplicate names (`opencode`, `opencode-2`, `opencode-3` — documented by `test_unique_id_deduplication`), which contradicts the rule.

## Goals

- `create_profile_from_preset` rejects a second profile for the same application.
- Existing profiles (created before this change, no identity field) are covered too.
- The rejection surfaces as a clear message in the wizard's existing `submitError` path, naming the existing profile.

## Non-goals

- Duplicate *launches*/sessions of one profile stay allowed — only duplicate configs are blocked.
- No backfill/migration of `appId` onto existing profiles.
- No "merge profiles" UI.

## Design

**Identity field.** `AppProfile` gains `appId: Option<String>` (stored camelCase, `skip_serializing_if` none); `CreateProfileInput` gains the same (`#[serde(default)]`). `schema_version` stays 1 — the field is optional, old profiles deserialize fine.

**Enforcement** (Rust, `create_from_preset`, after name/command validation, before id assignment): scan existing profiles (`self.list()`), reject when either

1. the input `appId` is `Some` and equals an existing profile's `appId`, or
2. the command basenames match (case-insensitive) — this covers legacy profiles without `appId` and the same executable reached via different paths.

Error: `A sandbox for "<existing name>" already exists (profile "<existing id>"). Edit it instead of creating a new one.`

**Frontend.** Types gain `appId?: string | null`. Wizard passes `appId: catalogHit?.id ?? selectedDesktopId ?? null` — catalog id on a hit (canonical identity), discovered app id otherwise, null for manual commands (basename check covers those).

**Docs.** One line in `docs/profiles.md`: one profile per application, enforced at creation.

## Approaches

- **(a) `appId` field + basename check — chosen.** Catches the same catalog app even when reached via different binaries, and legacy profiles via basename. Small schema addition.
- (b) basename check only — no schema change, but misses the same app under two different executables and gives no canonical identity; strictly weaker for ~zero savings.
- (c) resolve command against the catalog at creation and compare catalog ids — runtime dependency on catalog.db inside the store; heavier, no benefit over (a).

## Tests

Rust (`store.rs`): duplicate by `appId` rejected; duplicate by basename (legacy profile) rejected; distinct apps allowed; `test_unique_id_deduplication` updated to assert the second same-app creation is rejected. Frontend: type-only change, compile-checked; existing wrapper tests untouched.