# Icon Cache Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [x]`) syntax for tracking.

**Goal:** Persist resolved app icons to disk so list icons load instantly across restarts.

**Architecture:** Extend `resolve_app_icon` in `src-tauri/src/icons.rs` with a disk cache layer between the existing in-memory `ICON_CACHE` and the platform resolve. One file per icon name in `~/.local/share/sandbox-it/icons/`, keyed by a std `DefaultHasher` hash (names contain `/`/`.` on macOS), content = data URL, empty file = cached miss, 30-day mtime TTL. Frontend unchanged.

**Tech Stack:** Rust (std only — `DefaultHasher`, `std::fs`, `std::os::unix::fs::FileTimesExt` in tests), Tauri v2.

**Spec:** `docs/superpowers/specs/2026-12-21-icon-cache-design.md`

## Global Constraints

- No new dependencies; std + existing crates only.
- Cache dir: `~/.local/share/sandbox-it/icons/` via new `paths::icon_cache_dir()`.
- TTL exactly 30 days (`Duration::from_secs(30 * 86400)` — `Duration::days` is unavailable in this toolchain), checked against cache-file mtime.
- Misses are cached (empty file) so absent icons don't re-walk the icon tree every launch.
- Existing in-memory caches (frontend `resolveIconCache`, backend `ICON_CACHE`) stay untouched.
- Cache is best-effort: any cache I/O error falls through to platform resolve.

## Review Focus

- macOS icon names are absolute paths (`/Applications/Foo.app`, `.../Contents/Resources`) — filename must be hashed so nothing escapes the cache dir → `cache_filename_is_hashed_and_stays_inside_dir`.
- App updated with a new icon must not serve the old one forever → `expired_cache_entry_is_ignored`.
- Partial/corrupt cache write must not stick as a cached miss for 30 days → atomic tmp+rename in `write_cache`, pinned by `cache_roundtrip_returns_cached_url` and `cache_stores_miss_as_empty_file`.
- Fresh install with no cache dir → `write_cache_creates_missing_dir`; `icon_cache_dir()` Err skips cache by construction (best-effort).

---

### Task 1: Disk-persisted icon cache

**Files:**
- Modify: `src-tauri/src/paths.rs` (add `icon_cache_dir()`, extend its test)
- Modify: `src-tauri/src/icons.rs` (cache helpers + wiring in `resolve_app_icon`, new tests)

**Interfaces:**
- Consumes: existing `ICON_CACHE`, `platform_icon_data_url(name) -> Option<String>` (both in `icons.rs`); `dirs::data_local_dir()` (already used in `paths.rs`).
- Produces:
  - `pub fn icon_cache_dir() -> Result<PathBuf, String>` — `data_local_dir()/sandbox-it/icons`
  - `fn cache_file(dir: &Path, name: &str) -> PathBuf` — `dir.join(format!("{:x}", hash))` via `DefaultHasher`
  - `fn read_cache(dir: &Path, name: &str, ttl: Duration) -> Option<Option<String>>` — `None` = no fresh entry; `Some(None)` = cached miss (empty file); `Some(Some(url))` = hit
  - `fn write_cache(dir: &Path, name: &str, value: Option<&str>)` — create dir, write `<hash>.tmp`, rename over `<hash>`; miss writes empty file
  - `const CACHE_TTL: Duration` = `Duration::from_secs(30 * 86400)`

- [x] **Step 1: Write the failing tests** in `src-tauri/src/icons.rs` `mod tests` (import `cache_file`, `read_cache`, `write_cache`, `CACHE_TTL` from `super`):

```rust
#[test]
fn cache_roundtrip_returns_cached_url() {
    let dir = tmp_dir("cache-hit");
    write_cache(&dir, "foo", Some("data:image/png;base64,AA"));
    assert_eq!(read_cache(&dir, "foo", CACHE_TTL), Some(Some("data:image/png;base64,AA".to_string())));
}

#[test]
fn cache_stores_miss_as_empty_file() {
    let dir = tmp_dir("cache-miss");
    write_cache(&dir, "gone", None);
    assert_eq!(read_cache(&dir, "gone", CACHE_TTL), Some(None));
}

#[test]
fn write_cache_creates_missing_dir() {
    let dir = tmp_dir("cache-new-dir").join("nested");
    write_cache(&dir, "foo", Some("data:image/svg+xml;base64,AA"));
    assert_eq!(read_cache(&dir, "foo", CACHE_TTL), Some(Some("data:image/svg+xml;base64,AA".to_string())));
}

#[test]
fn cache_filename_is_hashed_and_stays_inside_dir() {
    let dir = tmp_dir("cache-names");
    for name in ["../../etc/passwd", "/Applications/Foo.app"] {
        assert!(cache_file(&dir, name).starts_with(&dir));
    }
}

#[test]
fn expired_cache_entry_is_ignored() {
    let dir = tmp_dir("cache-expired");
    write_cache(&dir, "old", Some("data:image/png;base64,AA"));
    assert_eq!(read_cache(&dir, "old", std::time::Duration::ZERO), None);
    assert_eq!(read_cache(&dir, "old", CACHE_TTL), Some(Some("data:image/png;base64,AA".to_string())));
}
```

- [x] **Step 2: Run to verify failure**

Run: `cd src-tauri && cargo test icons::tests::cache_roundtrip`
Expected: compile error — `write_cache`/`read_cache`/`cache_file` not defined.

- [x] **Step 3: Add `icon_cache_dir()` to `src-tauri/src/paths.rs`**

```rust
pub fn icon_cache_dir() -> Result<PathBuf, String> {
    dirs::data_local_dir()
        .map(|base| base.join(APP_DIR_NAME).join("icons"))
        .ok_or_else(|| "Could not determine user local data directory".to_string())
}
```

Extend the existing `paths.rs` test with: `assert!(icon_cache_dir().expect(...).ends_with("sandbox-it/icons"))`.

- [x] **Step 4: Implement cache helpers + wire into `resolve_app_icon`** in `src-tauri/src/icons.rs`:

- `hash_name(name) -> u64` via `DefaultHasher::new()` + `Write` + `finish()`.
- `read_cache(dir, name, ttl)`: metadata → expired (`mtime.elapsed() > ttl`) or missing → `None`; empty file → `Some(None)`; else read → `Some(Some(contents))` (read errors → `None`).
- `write_cache`: `create_dir_all`, `fs::write(dir/<hash>.tmp, value.unwrap_or(""))`, `fs::rename` over final; on any error remove tmp and ignore (best-effort).
- `resolve_app_icon(name)` becomes: in-memory hit → return; else `icon_cache_dir().ok()` → fresh disk hit → insert into `ICON_CACHE`, return; else `platform_icon_data_url(name)` → `write_cache` → insert into `ICON_CACHE` → return. Disk errors skip the layer entirely.

- [x] **Step 5: Run all tests**

Run: `cd src-tauri && cargo test`
Expected: all pass, including new cache tests and existing icon/paths tests.

- [x] **Step 6: Commit**

```bash
git add src-tauri/src/paths.rs src-tauri/src/icons.rs
git commit -m "feat(icons): persist resolved icons to disk cache"
```