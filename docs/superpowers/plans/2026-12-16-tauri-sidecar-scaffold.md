# Sandbox-It Milestone 1: Tauri v2 + Svelte 5 + `srt-sidecar` Scaffold Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Scaffold the Sandbox-It Tauri v2 desktop application with a Svelte 5 + TypeScript + Vite + Tailwind CSS v4 + `shadcn-svelte` frontend, reproducible `srt-sidecar` + `apply-seccomp` bundling, shared pure-Rust paths, contrast-safe system theme adoption, and an async `--check-env` host diagnostics view.

**Architecture:** Tauri v2 (`src-tauri/`) hosts a Svelte 5 SPA (`src/`) styled with `shadcn-svelte` CSS variables. A shared pure-Rust `paths.rs` module defines XDG/macOS storage locations for both the GUI and future headless `sandbox-it --run` mode (`main.rs` reserves the early CLI hook before Tauri initializes). `scripts/build-sidecar.sh` compiles `../sandbox-runtime/src/cli.ts` via `bun build --compile` into `src-tauri/binaries/srt-sidecar-<target-triple>` alongside `vendor/seccomp/<arch>/apply-seccomp`. Async Rust commands expose `check_env` (explicitly passing resolved `apply-seccomp` support) and `get_system_theme` (reading XDG portal / Omarchy / KDE / GTK4 theme hints with timeout-safe fallbacks).

**Tech Stack:** Tauri v2, Rust, Svelte 5, TypeScript, Vite, Tailwind CSS v4, `shadcn-svelte` (`bits-ui`, `lucide-svelte`), `pnpm`, `bun`.

**Spec:**
- `docs/superpowers/specs/2026-12-16-tauri-sidecar-scaffold-design.md`
- `docs/superpowers/specs/2026-12-16-product-ux-and-presets-draft.md` (overall Phase 1 product direction)

## Global Constraints
- Package manager: `pnpm`.
- Tauri identifier: `com.sandbox-it.app`; product name: `sandbox-it`.
- Config/data/socket paths come exclusively from `src-tauri/src/paths.rs` (`~/.config/sandbox-it`, `~/.local/share/sandbox-it`, `$XDG_RUNTIME_DIR/sandbox-it/daemon.sock` on Linux; `~/Library/Application Support/sandbox-it` & `~/Library/Caches/sandbox-it/daemon.sock` on macOS) — never Tauri's `app_config_dir()` so GUI and headless `--run` always agree.
- Supported platforms: Linux (all WMs/DEs + WSL2/WSLg) first, then macOS (no Windows).
- No re-implementation of OS sandboxing in this repo; all sandboxing delegates to `srt-sidecar`.
- UX follows Desktop HIG (GNOME/KDE HIG + Flatseal/LuLu patterns) using `shadcn-svelte` CSS variables.

## Review Focus
- `srt-sidecar --check-env` exits non-zero or emits invalid JSON: `check_env` must return a structured, actionable error string without blocking the UI thread or panicking.
- Packaged Linux FHS split (`/usr/bin/srt-sidecar` vs `/usr/lib/sandbox-it/binaries/vendor/seccomp/<arch>/apply-seccomp`): `resolve_seccomp_path` must locate `apply-seccomp` across both dev and bundled layouts so Linux seccomp never silently breaks.
- `app_config_dir()` vs headless `--run` path mismatch: `paths.rs` must derive canonical `sandbox-it` paths identically with or without a Tauri `AppHandle`.
- Missing, malformed, or hanging D-Bus portal / Omarchy `colors.toml` / KDE `kdeglobals`: `get_system_theme` must run asynchronously with short subprocess timeouts and fall back cleanly to `color_scheme: "dark" | "light"`.
- Bright or low-contrast system accent colors: `theme.svelte.ts` must validate `#RRGGBB` hex strings and compute WCAG relative luminance for `--primary-foreground` (`#000000` vs `#ffffff`) so buttons stay readable, with `System (Full)` / `System (Accent)` / `Light` / `Dark` override modes.

---

### Task 1: Sidecar Build & Verification Script

**Files:**
- Create: `scripts/build-sidecar.sh`
- Create: `.gitignore`

**Interfaces:**
- Produces: `src-tauri/binaries/srt-sidecar-<target-triple>` (executable) and `src-tauri/binaries/vendor/seccomp/<arch>/apply-seccomp` (executable on Linux).

- [ ] **Step 1: Create `.gitignore`**

Ignore `node_modules/`, `dist/`, `src-tauri/target/`, `src-tauri/binaries/srt-sidecar-*`, and `src-tauri/binaries/vendor/`.

- [ ] **Step 2: Write `scripts/build-sidecar.sh`**

Create executable `scripts/build-sidecar.sh` (`set -euo pipefail`) that:
1. Resolves repo root and `SANDBOX_RUNTIME_DIR="${SANDBOX_RUNTIME_DIR:-$REPO_ROOT/../sandbox-runtime}"` (failing fast with an actionable error if `src/cli.ts` is missing).
2. Detects `TARGET_TRIPLE` via `rustc -vV | awk '/^host:/{print $2}'`.
3. Runs `bun build --compile "$SANDBOX_RUNTIME_DIR/src/cli.ts" --outfile "$REPO_ROOT/src-tauri/binaries/srt-sidecar-${TARGET_TRIPLE}"`.
4. On Linux, maps arch (`x86_64` -> `x64`, `aarch64` -> `arm64`), verifies `$SANDBOX_RUNTIME_DIR/vendor/seccomp/${ARCH}/apply-seccomp` exists (failing fast if missing), and copies it to `src-tauri/binaries/vendor/seccomp/${ARCH}/apply-seccomp` (`chmod +x`).

- [ ] **Step 3: Run `scripts/build-sidecar.sh` and verify `--check-env` output**

Run:
```bash
./scripts/build-sidecar.sh
./src-tauri/binaries/srt-sidecar-$(rustc -vV | awk '/^host:/{print $2}') --check-env
```
Expected: Exit code `0` and valid JSON containing `"version"`, `"dependencies"`, and `"hostEnvironment"`.

- [ ] **Step 4: Commit**

```bash
git add .gitignore scripts/build-sidecar.sh
git commit -m "chore: add srt-sidecar build script"
```

---

### Task 2: Tauri v2 + Svelte 5 + Tailwind v4 + `shadcn-svelte` Project Scaffold

**Files:**
- Create: `package.json`, `pnpm-lock.yaml`, `vite.config.ts`, `svelte.config.js`, `tsconfig.json`, `index.html`, `components.json`
- Create: `src/app.css`, `src/main.ts`, `src/App.svelte`, `src/lib/utils.ts`
- Create: `src/lib/components/ui/*` (minimal `shadcn-svelte` primitives: `button`, `badge`, `card`)
- Create: `src-tauri/Cargo.toml`, `src-tauri/build.rs`, `src-tauri/tauri.conf.json`, `src-tauri/capabilities/default.json`, `src-tauri/src/main.rs`, `src-tauri/src/lib.rs`, `src-tauri/icons/*`

**Interfaces:**
- Produces: Buildable Tauri v2 + Svelte 5 + `shadcn-svelte` workspace with `pnpm dev`, `pnpm build`, `pnpm check`, `pnpm build:sidecar`, and `cargo check`, plus early `--run` CLI hook in `src-tauri/src/main.rs`.

- [ ] **Step 1: Initialize `package.json` and install dependencies via `pnpm`**

Install:
- Runtime: `@tauri-apps/api`, `bits-ui`, `lucide-svelte`, `clsx`, `tailwind-merge`, `tailwind-variants`
- Dev: `@tauri-apps/cli`, `svelte`, `@sveltejs/vite-plugin-svelte`, `@sveltejs/tsconfig`, `svelte-check`, `typescript`, `vite`, `tailwindcss`, `@tailwindcss/vite`, `tw-animate-css`
Scripts: `"dev": "vite"`, `"build": "vite build"`, `"check": "svelte-check --tsconfig ./tsconfig.json"`, `"tauri": "tauri"`, `"build:sidecar": "./scripts/build-sidecar.sh"`.

- [ ] **Step 2: Configure Vite, TypeScript, Svelte 5, Tailwind v4, and `shadcn-svelte`**

- `vite.config.ts`: `@tailwindcss/vite`, `svelte()`, `$lib` alias (`path.resolve('./src/lib')`), Tauri dev server config (`clearScreen: false`, `server.port: 1420`, `strictPort: true`).
- `src/app.css`: `@import "tailwindcss";`, `@import "tw-animate-css";`, and `shadcn-svelte` `@theme inline` + `:root` / `.dark` semantic CSS custom properties (`--background`, `--foreground`, `--card`, `--card-foreground`, `--primary`, `--primary-foreground`, `--secondary`, `--secondary-foreground`, `--muted`, `--muted-foreground`, `--accent`, `--accent-foreground`, `--destructive`, `--border`, `--input`, `--ring`, `--radius`).
- `components.json` + `src/lib/utils.ts` (`cn(...)`) + `Button`, `Badge`, `Card` primitives.

- [ ] **Step 3: Initialize `src-tauri/` crate, `tauri.conf.json`, and early CLI hook**

- `src-tauri/Cargo.toml`: `tauri = "2"`, `serde = { version = "1", features = ["derive"] }`, `serde_json = "1"`, `dirs = "6"`, `toml = "0.8"`.
- `src-tauri/tauri.conf.json`:
  - `productName`: `"sandbox-it"`, `identifier`: `"com.sandbox-it.app"`
  - `build`: `beforeDevCommand: "pnpm dev"`, `beforeBuildCommand: "pnpm build"`, `devUrl: "http://localhost:1420"`, `frontendDist: "../dist"`
  - `bundle.externalBin`: `["binaries/srt-sidecar"]`, `bundle.resources`: `["binaries/vendor/**"]`
- `src-tauri/src/main.rs`: check `std::env::args()` for `--run` before calling `sandbox_it_lib::run()` (returning a clean placeholder stderr message + exit code `2` until Milestone 4 implements the bridge).
- Create valid minimal icons in `src-tauri/icons/`.

- [ ] **Step 4: Verify frontend typecheck, Vite build, and Rust `cargo check`**

Run:
```bash
pnpm check && pnpm build && (cd src-tauri && cargo check)
```
Expected: All three exit `0` with no errors.

- [ ] **Step 5: Commit**

```bash
git add package.json pnpm-lock.yaml vite.config.ts svelte.config.js tsconfig.json index.html components.json src src-tauri
git commit -m "chore: scaffold Tauri v2 + Svelte 5 + shadcn-svelte app"
```

---

### Task 3: Shared Rust `paths`, Async `check_env`, and Timeout-Safe `get_system_theme`

**Files:**
- Create: `src-tauri/src/paths.rs`
- Create: `src-tauri/src/sidecar.rs`
- Create: `src-tauri/src/theme.rs`
- Modify: `src-tauri/src/lib.rs`

**Interfaces:**
- Produces pure-Rust helpers (`paths.rs`):
  - `config_dir() -> Result<PathBuf, String>` (`<xdg_config>/sandbox-it`)
  - `profiles_dir() -> Result<PathBuf, String>` (`<config_dir>/profiles`)
  - `runtime_configs_dir() -> Result<PathBuf, String>` (`<config_dir>/runtime`)
  - `logs_dir() -> Result<PathBuf, String>` (`<xdg_data>/sandbox-it/logs`)
  - `daemon_socket_path() -> Result<PathBuf, String>` (`$XDG_RUNTIME_DIR/sandbox-it/daemon.sock` on Linux, `~/Library/Caches/sandbox-it/daemon.sock` on macOS)
- Produces Tauri commands:
  - `async fn check_env(app: tauri::AppHandle) -> Result<serde_json::Value, String>`
  - `async fn get_system_theme() -> SystemTheme` where `SystemTheme { color_scheme: String, accent_color: Option<String>, source: String, palette: Option<ThemePalette> }` and `ThemePalette { background: Option<String>, foreground: Option<String>, card: Option<String>, border: Option<String>, muted: Option<String> }`
- Produces helper (`sidecar.rs`):
  - `resolve_sidecar_path(app: &tauri::AppHandle) -> Result<PathBuf, String>`
  - `resolve_seccomp_path(app: &tauri::AppHandle) -> Option<PathBuf>`

- [ ] **Step 1: Write failing unit tests in `paths.rs`, `sidecar.rs`, and `theme.rs`**

In `paths.rs`:
- `test_profile_and_runtime_paths_under_sandbox_it`: verifies `profiles_dir()` ends with `sandbox-it/profiles` and `runtime_configs_dir()` ends with `sandbox-it/runtime`.

In `sidecar.rs`:
- `test_parse_check_env_json_valid`: parses valid `--check-env` JSON.
- `test_parse_check_env_json_invalid_returns_err`: malformed stdout returns actionable `Err(...)`.
- `test_resolve_seccomp_prefers_existing_candidate`: verifies candidate search order returns the first existing `apply-seccomp` path.

In `theme.rs`:
- `test_parse_omarchy_colors_toml`: parses sample `colors.toml` (`background`, `foreground`, `accent`, `color0`..`color15`) into `ThemePalette` + `accent_color`, validating `#RRGGBB` format.
- `test_parse_kdeglobals_colors`: parses `[Colors:Window]` `BackgroundNormal`/`ForegroundNormal` and `[General]` `AccentColor` (`R,G,B` -> `#RRGGBB`).
- `test_parse_portal_color_scheme_and_accent`: parses `xdg-desktop-portal` `gdbus` variant output for `color-scheme` (`1` = dark, `2` = light) and RGB float tuple `(r, g, b)` -> `#RRGGBB`.
- `test_reject_invalid_hex_color`: invalid color values return `None`.

- [ ] **Step 2: Run `cargo test` to verify tests fail**

Run: `cd src-tauri && cargo test`
Expected: FAIL (modules/functions not yet implemented).

- [ ] **Step 3: Implement `paths.rs`, `sidecar.rs`, `theme.rs`, and register in `lib.rs`**

- `paths.rs`: pure-Rust XDG/macOS path builders using `dirs` (`config_dir`, `data_local_dir`, `runtime_dir`/`cache_dir`).
- `sidecar.rs`:
  - `resolve_sidecar_path` checks `executable_dir/srt-sidecar` (bundled), `executable_dir/srt-sidecar-<triple>`, and dev fallback `CARGO_MANIFEST_DIR/binaries/srt-sidecar-<triple>`.
  - `resolve_seccomp_path` checks `resource_dir/binaries/vendor/seccomp/<arch>/apply-seccomp`, `executable_dir/vendor/seccomp/<arch>/apply-seccomp`, and dev fallback `CARGO_MANIFEST_DIR/binaries/vendor/seccomp/<arch>/apply-seccomp`.
  - `check_env` runs in `tauri::async_runtime::spawn_blocking` so it never blocks the UI thread, invokes `<sidecar> --check-env`, checks exit status, and parses stdout JSON.
- `theme.rs`:
  - `get_system_theme` runs in `tauri::async_runtime::spawn_blocking`; reads native palette files first (Omarchy `~/.config/omarchy/current/theme/colors.toml`, KDE `~/.config/kdeglobals`, GTK4 CSS) and queries `xdg-desktop-portal` (`gdbus` with a short timeout via `timeout 1s` or child wait loop so a missing/hung portal never blocks startup; `gsettings` fallback on Linux; `defaults read -g AppleInterfaceStyle` on macOS).
- Register `check_env` and `get_system_theme` in `src-tauri/src/lib.rs`.

- [ ] **Step 4: Run `cargo test` to verify tests pass**

Run: `cd src-tauri && cargo test`
Expected: All tests PASS.

- [ ] **Step 5: Commit**

```bash
git add src-tauri/src/paths.rs src-tauri/src/sidecar.rs src-tauri/src/theme.rs src-tauri/src/lib.rs
git commit -m "feat: add shared paths, async check_env, and system theme commands"
```

---

### Task 4: Svelte 5 Contrast-Safe Theme Engine & `--check-env` Host Diagnostics UI

**Files:**
- Create: `src/lib/types/sandbox.ts`
- Create: `src/lib/theme.svelte.ts`
- Create: `src/lib/components/HostDiagnosticsCard.svelte`
- Modify: `src/App.svelte`

**Interfaces:**
- Consumes: Tauri commands `check_env` and `get_system_theme` from Task 3.
- Produces:
  - `contrastForeground(hex: string): '#000000' | '#ffffff'` (WCAG relative luminance helper)
  - `themeStore` (`mode: 'system-full' | 'system-accent' | 'light' | 'dark'`) applying validated CSS variables to `document.documentElement`
  - `CheckEnvResult` & `SystemTheme` TypeScript types matching `sandbox-runtime-spec.md` §10.

- [ ] **Step 1: Define `CheckEnvResult` & `SystemTheme` types in `src/lib/types/sandbox.ts`**

Match `srt --check-env` output (`version`, `dependencies: { errors, warnings }`, `hostEnvironment`, `resolvedCapabilities`) and Rust `SystemTheme` / `ThemePalette`.

- [ ] **Step 2: Implement `src/lib/theme.svelte.ts`**

Svelte 5 rune store that:
- Validates `#RRGGBB` hex values before touching any CSS property.
- Computes WCAG relative luminance in `contrastForeground(hex)` so `--primary-foreground` automatically flips to `#000000` on bright system accents (yellow/cyan/lime) and `#ffffff` on darker accents.
- Calls `invoke<SystemTheme>('get_system_theme')`, listens to `window.matchMedia('(prefers-color-scheme: dark)')`, applies `.dark` class and CSS variables for `system-full` | `system-accent` | `light` | `dark`, cleanly clears overrides when switching back to `light`/`dark`, and persists the user's mode in `localStorage`.

- [ ] **Step 3: Build `HostDiagnosticsCard.svelte` and wire `src/App.svelte`**

Compact Desktop HIG layout:
- Header bar with app title (`Sandbox-It`), Theme mode selector (`System (Full)`, `System (Accent)`, `Light`, `Dark`), and **Re-check** button.
- `HostDiagnosticsCard.svelte` displaying `srt-sidecar` version, detected theme source badge, platform/display server/audio daemon/GPU/WSL status, actionable dependency errors/warnings (e.g., `usernsRestricted` remediation), and collapsible raw JSON preview.

- [ ] **Step 4: Run full verification**

Run:
```bash
pnpm check && pnpm build && (cd src-tauri && cargo test && cargo check)
```
Expected: All checks, builds, and tests pass cleanly.

- [ ] **Step 5: Commit**

```bash
git add src/
git commit -m "feat: add contrast-safe system theme engine and check-env diagnostics UI"
```

---

## Self-Review
- **Spec coverage:** Covers `pnpm`, `com.sandbox-it.app`, shared `paths.rs` (GUI + `--run` consistency), Svelte 5 + Vite + Tailwind v4 + `shadcn-svelte`, `scripts/build-sidecar.sh` with `apply-seccomp`, `resolve_seccomp_path` across dev & Linux FHS bundles, async `check_env`, timeout-safe `get_system_theme`, WCAG `--primary-foreground` contrast calculation, early `--run` hook in `main.rs`, and Desktop HIG diagnostics UI.
- **Type consistency:** `CheckEnvResult`, `SystemTheme`, and `ThemePalette` fields match verbatim across Rust (`theme.rs`) and TypeScript (`sandbox.ts`).
- **Review Focus coverage:** Every failure mode in Review Focus maps directly to an explicit test or safeguard in Tasks 1, 3, or 4.
