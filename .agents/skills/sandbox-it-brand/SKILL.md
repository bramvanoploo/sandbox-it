---
name: sandbox-it-brand
description: Use when recreating, recoloring, exporting, or modifying the Sandbox-It "Isometric Vault" logo, app icons, animated loading splash, or system tray icons. Includes exact 64×64 SVG coordinates, theme token recipes, and single-command generator instructions suitable for small local LLMs.
---

# Sandbox-It Brand Logo (`Isometric Vault`)

Use this skill whenever you need to:
- Regenerate logo variants in a new color scheme/theme
- Export SVG, PNG, WebP, ICO, ICNS, APNG, or GIF assets
- Edit the vector geometry or animation timing
- Update the in-app header logo, About icon, loading splash, or system tray icons

**Single source of truth:** `scripts/brand-logo.ts`
Do **not** hand-edit generated files in `assets/brand/` or `src-tauri/icons/` — update tokens/flags and regenerate.

---

## 1. Exact Master Geometry (`viewBox="0 0 64 64"`)

The Isometric Vault consists of a pointy-top regular hexagon chamber enclosing a suspended 3-face isometric cube.

| Element | SVG Tag | Exact Coordinates / Attributes |
| --- | --- | --- |
| Outer hex chamber | `<polygon>` | `points="32,7 53.65,19.5 53.65,44.5 32,57 10.35,44.5 10.35,19.5"` `stroke-linejoin="round"` `stroke-width="3.9"` (`4.8` when `<= 24px`) |
| Corner depth struts | `<path>` | `d="M32 7V19.5M53.65 44.5L42.8 38.25M10.35 44.5L21.2 38.25"` `stroke-opacity="0.28"` `stroke-width="2.1"` `stroke-linecap="round"` *(omit at `<= 24px` or tray `idle`/`bypassed`)* |
| Inner cube — Top face | `<polygon>` | `points="32,19.5 42.8,25.75 32,32 21.2,25.75"` `fill-opacity="0.9"` |
| Inner cube — Left face | `<polygon>` | `points="21.2,25.75 32,32 32,44.5 21.2,38.25"` `fill-opacity="0.6"` |
| Inner cube — Right face | `<polygon>` | `points="42.8,25.75 32,32 32,44.5 42.8,38.25"` `fill-opacity="1"` |
| Simplified inner hex (`<= 24px`) | `<polygon>` | `points="32,19.5 42.8,25.75 42.8,38.25 32,44.5 21.2,38.25 21.2,25.75"` |
| Bypassed slash (tray only) | `<line>` | `x1="15" y1="15" x2="49" y2="49"` `stroke-width="4.8"` `stroke-linecap="round"` |
| Tray status dot | `<circle>` | Background cutout `cx="51" cy="51" r="9.5"`, colored dot `cx="51" cy="51" r="7"` |

### Minimal Standalone SVG Blueprint

Replace `FRAME_COLOR` and `PRIMARY_COLOR` with valid 6-digit hex colors:

```xml
<svg width="64" height="64" viewBox="0 0 64 64" fill="none" xmlns="http://www.w3.org/2000/svg">
  <polygon points="32,7 53.65,19.5 53.65,44.5 32,57 10.35,44.5 10.35,19.5"
           stroke="FRAME_COLOR" stroke-width="3.9" stroke-linejoin="round"/>
  <path d="M32 7V19.5M53.65 44.5L42.8 38.25M10.35 44.5L21.2 38.25"
        stroke="FRAME_COLOR" stroke-opacity="0.28" stroke-width="2.1" stroke-linecap="round"/>
  <polygon points="32,19.5 42.8,25.75 32,32 21.2,25.75" fill="PRIMARY_COLOR" fill-opacity="0.9"/>
  <polygon points="21.2,25.75 32,32 32,44.5 21.2,38.25" fill="PRIMARY_COLOR" fill-opacity="0.6"/>
  <polygon points="42.8,25.75 32,32 32,44.5 42.8,38.25" fill="PRIMARY_COLOR"/>
</svg>
```

---

## 2. Color Tokens

| Token | CLI Flag | Dark Default | Light Default | Role |
| --- | --- | --- | --- | --- |
| `primary` | `--primary` | `#3b82f6` | `#2563eb` | Suspended inner cube & hyphen `-` accent |
| `frame` | `--frame` | `#f4f4f5` | `#18181b` | Outer hexagon chamber & depth struts |
| `text` | `--text` | `#f4f4f5` | `#18181b` | `Sandbox` and `It` wordmark letters |
| `bg` | `--bg` | `#0b0e12` | `#f4f4f5` | GIF background & tray dot cutout |
| `tileStart` | `--tile-start` | `#1a1f2c` | `#1a1f2c` | App icon squircle gradient top |
| `tileEnd` | `--tile-end` | `#0d1017` | `#0d1017` | App icon squircle gradient bottom |
| `tilePrimary` | `--tile-primary` | `#60a5fa` | `#60a5fa` | Inner cube inside app icon tile |
| `tileFrame` | `--tile-frame` | `#f4f4f5` | `#f4f4f5` | Outer hex inside app icon tile |

Tray state dot colors: `strict` `#22c55e`, `balanced` `#3b82f6`, `attention` `#f59e0b`, `bypassed` `#ef4444`.

### Ready-to-Use Theme Recipes

```bash
# Nord
bun scripts/generate-brand-assets.ts --theme nord --primary '#88c0d0' --frame '#eceff4' --text '#eceff4' --bg '#2e3440' --out assets/brand-nord

# Catppuccin Mocha
bun scripts/generate-brand-assets.ts --theme catppuccin --primary '#89b4fa' --frame '#cdd6f4' --text '#cdd6f4' --bg '#1e1e2e' --out assets/brand-catppuccin

# Gruvbox Dark
bun scripts/generate-brand-assets.ts --theme gruvbox --primary '#fabd2f' --frame '#ebdbb2' --text '#ebdbb2' --bg '#282828' --out assets/brand-gruvbox

# Tokyo Night
bun scripts/generate-brand-assets.ts --theme tokyonight --primary '#7aa2f7' --frame '#c0caf5' --text '#c0caf5' --bg '#1a1b26' --out assets/brand-tokyonight

# Dracula
bun scripts/generate-brand-assets.ts --theme dracula --primary '#bd93f9' --frame '#f8f8f2' --text '#f8f8f2' --bg '#282a36' --out assets/brand-dracula

# High-Contrast Light
bun scripts/generate-brand-assets.ts --theme hc-light --primary '#0050d8' --frame '#09090b' --text '#09090b' --bg '#ffffff' --out assets/brand-hc-light
```

---

## 3. Common CLI Commands

```bash
# Full official brand suite into assets/brand/
pnpm brand:build

# Regenerate AND update src-tauri/icons/* + public/favicon.{svg,ico}
bun scripts/generate-brand-assets.ts --sync-app-icons

# Fast SVG + PNG subset for a custom theme
bun scripts/generate-brand-assets.ts --theme emerald --primary '#10b981' --frame '#ecfdf5' --text '#ecfdf5' --bg '#06201a' --formats svg,png --out assets/brand-emerald

# Custom animation frame count & duration
bun scripts/generate-brand-assets.ts --theme amber --primary '#f59e0b' --frames 36 --duration 2400 --formats svg,apng,gif --out assets/brand-amber
```

All hex flags must be 6-digit `#rrggbb` strings.

---

## 4. Codebase Map (Every Logo Touchpoint)

| File | Purpose |
| --- | --- |
| `scripts/brand-logo.ts` | Master geometry, themes, SVG/frame renderers, pure-TS ICO/ICNS/APNG/GIF encoders |
| `scripts/generate-brand-assets.ts` | CLI rasterizer producing `assets/brand/` (and optional `--sync-app-icons`) |
| `scripts/brand-logo.test.ts` | Unit tests for SVG geometry, theme validation, animation math, binary encoders |
| `assets/brand/` | Generated SVG, PNG, WebP, ICO, ICNS, animated SVG, APNG, and GIF assets |
| `src/lib/components/BrandLogo.svelte` | Reusable Svelte logo component (`mark`, `horizontal`, `stacked`; `size`, `animated`, `mono`) |
| `src/lib/brand-splash.ts` | `dismissAppSplash()` helper to fade out and remove `#app-splash` |
| `index.html` | Pre-mount centered animated loading splash (`#app-splash`) + favicon links |
| `public/splash-wave-grid.js` | Interactive, theme-aware Wave Grid canvas background (`fog=0.2`, `tilt=50°`) for `#app-splash` |
| `public/theme-bootstrap.js` | Applies saved `--background`, `--foreground`, `--primary`, and `.dark` before first paint |
| `src/lib/theme.svelte.ts` | Persists `{ dark, bg, fg, primary }` into `localStorage` for `theme-bootstrap.js` |
| `src/App.svelte` | Top-left sidebar header (`BrandLogo variant="horizontal"`), empty state, splash dismissal |
| `src/lib/components/AboutPage.svelte` | About card logo (`BrandLogo variant="mark"`) |
| `src-tauri/src/tray.rs` | Procedural 32×32 supersampled Isometric Vault system tray icons (all 5 states + per-app badge) |
| `src-tauri/icons/` | Bundled desktop app icons (`.png`, `.ico`, `.icns`) |

---

## 5. Invariants & Guardrails

1. **Always preserve the 6-vertex outer hexagon + 3-face cube shading (`0.9` / `0.6` / `1.0`).** Those opacity ratios create the 3D volume from a single `primary` color.
2. **Simplify at `<= 24px`:** omit the 3 depth struts and swap the 3-face cube for the solid inner hexagon (`VAULT_GEOMETRY.innerHexPoints`).
3. **Keep wordmark spacing clean:** render `Sandbox<span class="text-primary">-</span>It` with no interior whitespace so accessibility tools and Playwright `getByText('Sandbox-It')` match cleanly.
4. **Keep `prefers-reduced-motion: reduce` support** in every animated SVG and in `#app-splash`.
5. **Check contrast:** `frame` and `text` must contrast clearly against `bg` (at least 4.5:1 for text).
6. **Verify after edits:** run `pnpm test:catalog`, `pnpm test`, `pnpm check`, and `cargo test` in `src-tauri`.
