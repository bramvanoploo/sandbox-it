# Design: Tauri v2 + Svelte 5 + `srt-sidecar` Scaffold

**Date:** 2026-12-16
**Size:** Small foundational scaffold (working Tauri v2 shell, Svelte 5 + `shadcn-svelte` frontend, `srt-sidecar` + `apply-seccomp` bundling, shared pure-Rust path layout, system theme adoption, and `--check-env` host diagnostics).

## Intent & Why
Establish a clean, verified Tauri v2 desktop application and headless `srt-sidecar` pipeline so Milestones 2–5 (profiles & presets, guided wizard & 5-tab UI, live sessions/prompts/activity/tray, macOS adapter) build without structural rework.

## Goals, Non-Goals & Anti-Goals
- **Goals:**
  - Working Tauri v2 app (`src-tauri/`) with a Svelte 5 + TypeScript + Vite + Tailwind CSS v4 + `shadcn-svelte` frontend (`src/`) managed via `pnpm`.
  - Reproducible `scripts/build-sidecar.sh` compiling `../sandbox-runtime/src/cli.ts` via `bun build --compile` into `src-tauri/binaries/srt-sidecar-<target-triple>` with Linux `vendor/seccomp/<arch>/apply-seccomp`.
  - Reliable `apply-seccomp` resolution across dev and packaged Linux layouts (`.deb`, AppImage, `.rpm`, `PKGBUILD`), where `externalBin` and `resources` live in different directories, by resolving the bundled `apply-seccomp` path explicitly (`seccomp.applyPath`).
  - Shared pure-Rust `paths` module (`~/.config/sandbox-it`, `~/.local/share/sandbox-it`, `$XDG_RUNTIME_DIR/sandbox-it/daemon.sock` on Linux; `~/Library/Application Support/sandbox-it` & `~/Library/Caches/sandbox-it/daemon.sock` on macOS) used identically by the Tauri GUI and headless `sandbox-it --run <profile-id>`.
  - Async Rust `check_env` and `get_system_theme` commands (non-blocking, timeout-safe) + Svelte 5 UI with WCAG-checked `--primary-foreground` contrast and host diagnostics card.
- **Non-Goals (for Milestone 1):**
  - Profile CRUD, app discovery, `--events-fd`/`--control-fd` live sessions, Activity Log, Prompts, or `.desktop`/`.app` launcher generation (Milestones 2–5).
- **Anti-Goals:**
  - Re-implementing OS sandboxing or capability resolution in Rust/TS; all sandboxing delegates 1:1 to `@bramvanoploo/sandbox-runtime`.

## Approaches Considered
1. **React + TypeScript + Tailwind + shadcn/ui:** Strong component ecosystem, rejected because you prefer not to use React.
2. **Angular (standalone + Signals) + Tailwind:** Familiar daily driver, rejected for heavier `@angular/cli` build overhead and boilerplate in a lightweight desktop utility.
3. **Svelte 5 + TypeScript + Vite + Tailwind CSS v4 + `shadcn-svelte` (Selected):** Minimal boilerplate, fast Vite dev/build cycle, `$state`/`$derived` runes for streaming UI state, and `shadcn-svelte` (`bits-ui` + Tailwind) CSS-variable theming.

## UI & Theming Standards
- **UX Philosophy (Desktop HIG + Flatseal / LuLu):** Compact Master–Detail layout, 5 orthogonal per-app tabs, boxed preference rows with 1-line subtitles, immediate Switches, and plain-English copy (full spec in `docs/superpowers/specs/2026-12-16-product-ux-and-presets-draft.md`).
- **System Theme Adoption:**
  - `shadcn-svelte` CSS variables (`--background`, `--foreground`, `--primary`, `--primary-foreground`, `--card`, `--border`, `--muted`, etc.) act as the single theming surface.
  - **Light / Dark + Accent:** Respect `prefers-color-scheme` and `xdg-desktop-portal` (`color-scheme` & `accent-color` on Linux) / `AppleInterfaceStyle` + CSS `AccentColor` (macOS).
  - **Linux Full-Palette Adapter (with contrast safety):** Optional Rust `get_system_theme` reads Omarchy (`~/.config/omarchy/current/theme/colors.toml`), KDE (`~/.config/kdeglobals`), or GTK4/GNOME hints. Frontend computes WCAG relative luminance for `--primary-foreground` (choosing `#000000` or `#ffffff` automatically so bright accent colors stay legible) and lets users switch between `System (Full)`, `System (Accent only)`, `Light`, and `Dark`.

## Architecture & Key Calls
- **Package Manager:** `pnpm`.
- **Tauri Identifier & Storage:** `identifier: "com.sandbox-it.app"`, `productName: "sandbox-it"`. Rather than relying on Tauri's `app_config_dir()` (which uses `com.sandbox-it.app` and isn't available before Tauri boots in `--run` mode), all paths go through `src-tauri/src/paths.rs` (`dirs::config_dir().join("sandbox-it")`, etc.).
- **Early Headless CLI Hook (`main.rs`):** `main()` inspects `std::env::args()` before calling `sandbox_it_lib::run()`, reserving `--run <profile-id>` for Milestone 4's zero-WebView launcher bridge.
- **Sidecar & `apply-seccomp` Bundling:**
  - `scripts/build-sidecar.sh` compiles `srt-sidecar-<target-triple>` and copies `vendor/seccomp/<arch>/apply-seccomp` into `src-tauri/binaries/vendor/seccomp/<arch>/apply-seccomp`.
  - `sidecar.rs` provides both `resolve_sidecar_path` and `resolve_seccomp_path` (checking Tauri `resource_dir` first in bundled apps and `src-tauri/binaries/vendor/seccomp/<arch>/apply-seccomp` in dev).
