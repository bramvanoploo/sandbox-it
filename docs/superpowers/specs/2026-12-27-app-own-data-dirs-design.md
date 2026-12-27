# App own data dirs: derive, auto-allow, and tell the user

## Intent

Sandboxing an app with a narrow preset (e.g. *Project only*, which allows writes
only to the project folder and `/tmp`) blocks the app's own state directory, so
the app cannot function. `pi-desktop` is blocked from `~/.pi-desktop`. The app's
own folders should be write-allowed automatically, and the user should be told
exactly what was allowed — without being asked.

## Goals

- An app's own folders are write-allowed without user action.
- The user sees precisely which folders were added, once at creation and once per
  change after creation.
- Grants live in `ownDataDirs`, so preset switches never strip them.

## Non-goals

- Auto-allowing arbitrary blocked paths (network, `~/.aws`, anything not
  name-matched to the app). Those keep the existing one-click Allow in Activity.
- Detecting state folders that are not named after the app.

## Anti-goals

- Turning the sandbox into a rubber stamp: a denial must never silently grant a
  path the user did not intend.

## Constraints found in the code

- The runtime **skips write paths that do not exist** on the host
  (`sandbox-runtime/src/sandbox/linux-sandbox-utils.ts:1393`). Granting a
  not-yet-created `~/.pi-desktop` does nothing; the folder must be created.
- The identity layer already exists: `derive_own_data_dirs`
  (`src-tauri/src/profiles/store.rs:223`) derives existence-checked
  `~/.config/<name>`, `~/.local/share/<name>`, `~/.var/app/<id>` and the macOS
  `~/Library` forms, and `merge_own_data_dirs` re-applies them on every preset
  switch. It has no `~/.<name>` form — that is the gap.
- `apply_path_allow_rule` (`src-tauri/src/sessions.rs:1528`) already records a
  write grant as an own data dir (protected, re-merged on preset switch).
- `backfill_own_data_dirs` only runs when `own_data_dirs` is empty, so an
  existing profile with a catalog-supplied dir never picks up new forms.

## Approaches considered

1. **Catalog rows only** — add `~/.pi-desktop` to `catalog.db`. Fixes one app,
   not the class. Rejected as the solution; still worth doing as data.
2. **Extend derivation only** — covers apps that already ran once outside the
   sandbox, misses first runs and oddly named folders. Partial.
3. **Denial-driven auto-allow of anything** — complete coverage, but any denial
   becomes a grant. Rejected (anti-goal).
4. **Extended derivation + narrow denial-driven auto-allow** — chosen. Covers
   first runs and unknown names; the narrow match keeps the sandbox honest. The
   narrow scope also makes post-creation changes rare (about one per app), so a
   dialog per change is not dialog fatigue.

## Design

### 1. Derivation (`src-tauri/src/profiles/store.rs`)

- Add `.{n}` to the relative-path list in `derive_own_data_dirs`, alongside
  `.config/{n}` and `.local/share/{n}`, for both the profile name and the binary
  identity. Existence-checked as today.
- Skip names in a small sensitive set (`ssh`, `aws`, `gnupg`, `kube`, `config`,
  `local`, `var`, `cache`) so an app named e.g. `ssh` can never win back
  `~/.ssh`, which the baseline denies.
- Call `backfill_own_data_dirs` unconditionally instead of only when the list is
  empty; it already de-duplicates. (Verified: nothing in the UI removes own dirs.)

### 2. Auto-allow on denial (`src-tauri/src/sessions.rs`)

In `handle_sidecar_line`, for a blocked **filesystem write** whose path is a
direct child of `$HOME` (exactly one component) whose name matches the profile
name or binary identity case-insensitively, and not sensitive:

- `fs::create_dir_all` the folder (the runtime skips non-existent write paths).
- Grant it through `grant_blocked_path_on_profile` (write), which records it in
  `ownDataDirs` and refuses when an explicit deny covers it. Ignore the error.
- Only when something actually changed: emit `sandbox-it://own-dir-allowed`
  (`{ profileId, appName, path }`) and record an Activity info entry
  "Allowed automatically — the app's own data folder".

The match predicate is extracted as a pure function and unit-tested.

### 3. UI

- **Creation:** when `create_profile_from_preset` resolves with a non-empty
  `ownDataDirs`, the wizard's final step replaces the preset list with a short
  "Its own folders (read + write)" summary and a single *Done* button that calls
  `onCreated`. No second dialog.
- **After creation:** `OwnDirAllowedModal.svelte`, modelled on
  `LaunchConflictModal`, shown by `App.svelte` on the event, listing the folder
  and noting it is kept across preset switches. One dialog per change.

## What's left to the builder

Exact placement of the auto-allow hook relative to the existing activity emit
batching, and whether the Activity entry should also carry the rule string.