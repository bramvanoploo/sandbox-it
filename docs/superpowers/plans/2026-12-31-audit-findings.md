# Audit findings implementation plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Fix all 16 findings from the 2026-12-31 repo audit on branch `fix/audit-findings`.

**Architecture:** Small independent fixes per finding, following existing patterns (atomic writes, locks, tests next to code). No new dependencies.

**Tech Stack:** Rust (Tauri v2), Svelte/TS (vitest), Bun (scripts tests), GitHub Actions.

**Spec:** `docs/superpowers/specs/2026-12-31-audit-findings-design.md`

## Global Constraints

- No version bumps, no tags, no pushes unless asked.
- No new dependencies.
- `shortcut:` comments are decisions, not defects.
- Toolchain paths: node/pnpm via nvm bin, bun at `~/.bun/bin`, cargo at `~/.cargo/bin`.
- After `tauri build`, `src-tauri/resources/catalog.db` re-dirties the tree (task 7 fixes this).

## Review Focus

- Wrapper `.app` must still launch after ad-hoc codesign (task 2 test).
- A second corrupt profile must not destroy the first backup (task 5 test).
- Same-second PID reuse must not pass the stamp check (task 4 test asserts format/precision change).
- Delete must remove both Linux desktop file and macOS bundle launchers (task 7 test).
- TS and Rust delta merge must agree on the shared fixture (task 8).

---

### Task 1: Packaging and docs (findings 1, 3-note)

**Files:**
- Modify: `README.md` (macOS install note: xattr one-liner, cask, MacPorts)
- Create: `packaging/homebrew/sandbox-it.rb` (cask template, version/sha placeholders + update note)
- Create: `packaging/macports/Portfile` (fetch universal .dmg, hdiutil attach, copy app, xattr in post-activate)
- Modify: `.github/workflows/optional-macos26.yml` (comment: Tahoe gap stays, kept optional)

- [x] No automated test; verify cask/Portfile by eye against Homebrew/MacPorts conventions. Commit.

### Task 2: Ad-hoc codesign wrapper launchers (finding 2)

**Files:**
- Modify: `src-tauri/src/macos_launcher.rs` (`install_macos_launcher_in_dir`: codesign bundle after plist write, macOS only)
- Test: extend `test_install_and_remove_macos_wrapper_app_bundle_and_icns_copy` with `codesign --verify`

- [x] Test asserts the installed bundle passes `codesign --verify --deep`. Run `cargo test test_install_and_remove_macos_wrapper` on macOS. Commit.

### Task 3: Inference `~/Applications` (finding 4)

**Files:**
- Modify: `src-tauri/src/inference.rs` (`installed`: also check `~/Applications`)
- Test: new test with a temp HOME? `installed` uses `/Applications` literal — refactor to accept dirs? Smallest: extract `installed_in_app_dirs(server_id, dirs)` and test with temp dir.

- [x] Test: LM Studio.app in temp dir → true; absent → false. Commit.

### Task 4: Microsecond PID stamps on macOS (finding 5)

**Files:**
- Modify: `src-tauri/src/sessions.rs` (`process_start_stamp` macOS: `proc_pidinfo`/`PROC_PIDTBSDINFO` p_starttime, fallback to `ps`)
- Test: stamp of a live `sleep` process is non-empty, stable across calls, and contains sub-second precision (digits beyond seconds); dead PID → None.

- [x] Run `cargo test process_start_stamp`. Commit.

### Task 5: Quarantine suffix + fsync (findings 6, 16)

**Files:**
- Modify: `src-tauri/src/profiles/store.rs` (quarantine: unique `.invalid.N` suffix; `atomic_write_json`: fsync temp file before rename, fsync parent dir after, cfg(unix))
- Test: two corrupt saves in sequence keep two `.invalid*` backups; atomic write still leaves one final file.

- [x] Run `cargo test` in store tests. Commit.

### Task 6: CI lipo check + catalog error logging (findings 7, 8)

**Files:**
- Modify: `.github/workflows/release.yml` (build job, macos-latest: `lipo -info` + `file` check after sidecar build)
- Modify: `src-tauri/src/catalog.rs` (`find_by_matcher`: eprintln on query/parse errors; keep None)

- [x] No unit test for CI step; catalog logging verified by `cargo test` in catalog tests. Commit.

### Task 7: delete_profile removes launchers; untrack catalog.db (findings 9, 10)

**Files:**
- Modify: `src-tauri/src/profiles/mod.rs` (`delete_profile`: remove launcher via `launcher::remove_launcher_in_dir` / `macos_launcher::remove_macos_launcher_in_dir` before store delete; ignore NotFound)
- Modify: `.gitignore` + `git rm --cached src-tauri/resources/catalog.db`
- Modify: `src-tauri/tauri.conf.json` (`beforeDevCommand`: `pnpm catalog:build && pnpm dev`)
- Test: new test — profile with launcher installed in temp apps dir, `delete_profile`-equivalent (store delete + launcher removal) leaves no desktop file/bundle.

- [x] Verify `pnpm catalog:validate` still passes and tree stays clean after `pnpm catalog:build`. Commit.

### Task 8: Shared delta-merge fixture (finding 11)

**Files:**
- Create: `scripts/fixtures/delta-merge.json` (input deltas + expected allowWrite/domains)
- Modify: `scripts/build-catalog.ts` (export `applyDeltas` if not exported)
- Create: `scripts/delta-merge.test.ts` (bun test: applyDeltas matches fixture)
- Modify: `src-tauri/src/profiles/store.rs` tests (create_from_preset with same deltas matches fixture expectations)

- [x] Run `bun test scripts/delta-merge.test.ts` and `cargo test delta`. Commit.

### Task 9: Lean + guard fixes (findings 12, 14, 15)

**Files:**
- Modify: `src-tauri/src/theme.rs` (`hex_radius` → `pub(crate)`), `src-tauri/src/tray_icon.rs` (delete copy, use theme's)
- Modify: `src-tauri/src/profiles/store.rs` (`find_duplicate_app`: canonicalized full path first, identity fallback)
- Modify: `src-tauri/src/bridge.rs` (Stop relay: remove SIGTERM, keep break)
- Test: duplicate guard — two same-basename paths allowed, same path rejected.

- [x] Run `cargo test`. Commit.

### Task 10: Icon cache key (finding 13)

**Files:**
- Verify: `src/lib/components/AppIcon.svelte` input — if `profile.icon` is a path, cache key already matches resolution key; document decision, no change. If display-name only, key on profile id + name in `get_app_icon` callers.

- [x] No commit unless change needed.

### Task 11: Full verification

- [x] `pnpm check`, `pnpm test`, `pnpm test:catalog`, `cargo test` (src-tauri). All green. Final commit if anything changed.
