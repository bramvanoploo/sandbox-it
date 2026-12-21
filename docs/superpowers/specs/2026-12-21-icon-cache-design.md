# Persistent icon cache — design (approved 2026-12-21)

## Intent

App-list icons resolve slowly on every launch: Linux walks `/usr/share/icons` trees per name, macOS spawns `osascript`/`sips` per `.app` bundle. Two in-memory caches already exist (frontend `resolveIconCache` Map, backend `ICON_CACHE` HashMap), so a second load *within a run* is fast — but every restart re-resolves everything. Goal: make icons load instantly after the first time, across restarts.

## Goals / non-goals

- Goals: persist resolved icons to disk; keep existing in-memory caches; no frontend change.
- Non-goals: cache size cap (skipped; worst case ~2 MB/icon, realistically much smaller), frontend-side caching, prefetching.

## Constraints

- Icon names can contain `/` and `.` (macOS stores absolute `.app`/`.icns` paths) — filenames must be safe.
- Resolution stays on the blocking pool (`get_app_icon` is already async).
- Cache lives under `~/.local/share/sandbox-it/` (derived data, like `logs/`, `app-data/`).

## Approach

One file per icon name in `~/.local/share/sandbox-it/icons/`, keyed by a stable FNV-1a hash of the name (std-only; `DefaultHasher` is unspecified across Rust releases and would orphan cache files after a toolchain upgrade; collision risk negligible for a handful of names). File content is the resolved data URL; an empty file caches a miss. `resolve_app_icon` checks disk before the platform resolve and writes after resolve. Existing in-memory caches stay in front, and a per-name lock makes resolution single-flight, so disk is touched at most once per name per launch even under concurrent first-time calls.

## Decisions

- **TTL: 30 days** on cache-file mtime — an app update that changes its icon must not stay stale forever; icons rarely change, so 30 days keeps restarts fast. Chosen over stat-ing source bundles (Linux names are theme names, not paths).
- **Hash filenames, not sanitized names** — avoids collisions and path injection; debuggability loss is acceptable for a cache.
- Misses cached too (empty file) so absent icons don't re-walk on every launch.

## Left to the builder

Exact function signatures and test wiring in `src-tauri/src/icons.rs` + `icon_cache_dir()` in `paths.rs`.