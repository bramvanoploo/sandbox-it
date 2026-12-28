# Sandbox-It Website Design

## Intent & Why
Modern software—and especially semi-autonomous AI agents and coding harnesses—acts like a black box. Users worry about which files, credentials (`~/.ssh`, cloud tokens), hardware, or websites an app accesses, yet OS sandboxing (`bubblewrap`, `seccomp`, macOS Seatbelt) is far too technical for everyday users.

Sandbox-It solves that complex problem with single-click presets, catalog automation, live review controls, and native launchers so anyone—even a child with minimal technical knowledge—can sandbox an app without breaking it. The website (`https://sandbox-it.sudo.systems`) mirrors that exact calm, guided experience from the very first frame.

## Goals, Non-Goals & Anti-Goals
- **Goals:**
  1. Exact experiential continuity with the desktop app: identical `#app-splash` loading screen (animated Isometric Vault SVG, wordmark, live `vX.Y.Z` version, interactive WebGL Wave Grid), exact Dark & Light themes from `src/app.css`, and the same Lucide icon grammar.
  2. Low-cognitive-load guided journey across 4 focused views (`Home`, `Walkthrough`, `Features`, `Download`) with simple top navigation and a linear "Next step →" guided footer.
  3. Complete, approachable feature walkthrough backed by real Dark & Light screenshots of the current app UI (Add App Wizard + ~21,500-app catalog + AI inference server picker, 9 categories / 23 built-in presets / custom presets / modification indicator, all 7 configuration tabs, live Activity allow/block review, crash prevention / own-folder safety, GUI launch vs native `.desktop`/`.app` launchers, single-instance guard, declared backends, system tray & autostart, diagnostics, and signed updates).
  4. Modern, fluid motion: GPU-composited scroll parallax layers, CSS scroll-reveal animations, interactive WebGL Wave Grid backdrop, click-to-zoom screenshot lightbox, responsive from 390px mobile to 1280px+ desktop, and full `prefers-reduced-motion: reduce` support.
  5. i18n-ready architecture so adding future languages requires only adding a locale dictionary file and registering it.
  6. Automated GitHub Pages deployment to `https://sandbox-it.sudo.systems` whenever a new version is released, plus manual dispatch and PR build validation.
- **Non-Goals:** Full developer docs portal (link to `docs/` on GitHub), interactive in-browser sandbox emulator, immediate multi-language translations, third-party analytics/trackers/CDN fonts.
- **Anti-Goals:** Walls of text, generic SaaS clichés (indigo/purple gradients, emoji icons, buzzword copy), overclaiming security (keep the honest pre-1.0 / best-effort early-development note from `README.md`), theme flash on load, stale hardcoded version numbers, 404 download links, or listing unpublished distribution channels (omit AUR until published).

## Constraints
- Custom domain: `https://sandbox-it.sudo.systems` (`CNAME` in built output, `base: '/'`).
- Zero external runtime scripts/fonts: system font stack, self-hosted `splash-wave-grid.js` reused from root `public/` (never forked).
- Single source of truth for version (`package.json` locally / GitHub Release API in CI), brand logo geometry (`scripts/brand-logo.ts`), and `splash-wave-grid.js`.
- All user-facing copy stored in `website/src/lib/i18n/` (`en.ts` + 13 lazy-loaded locale modules in `locales/`) via typed `Messages` interface covering 14 languages: the 8 most widely spoken (`en`, `zh`, `hi`, `es`, `ar`, `fr`, `bn`, `pt`) plus `nl`, `sv`, `fi`, `it`, `de`, and `ja`. Browser language is auto-detected on load (defaulting to English if unsupported); Arabic (`ar`) applies full RTL layout while keeping the `Sandbox-It` brand wordmark LTR.
- Theme auto-applies dark or light from the OS `prefers-color-scheme` setting on load (when no manual override is saved), with pre-paint bootstrap preventing flash of wrong theme or text direction.
- Omit AUR / `yay` / `paru` instructions on `/download` (not yet published on AUR).
- Must not break existing desktop app commands (`pnpm check`, `pnpm test`, `pnpm build`, `pnpm test:e2e`, `cargo test`).

## Approaches Considered
1. **Guided Multi-Page Story + Interactive App Chrome (Chosen):** 4 uncluttered pages (`Home`, `Walkthrough`, `Features`, `Download`) with an app-styled 7-tab explorer backed by real screenshots and smooth scroll parallax. Keeps every screen calm for non-technical visitors while honoring the app's look and feel.
2. **Single-Page Parallax Scrollytelling (Rejected):** Covering every feature in one continuous scroll risks feeling long and overwhelming for non-technical visitors.
3. **Full Desktop-App Mirror Sidebar Shell (Rejected):** Limits full-bleed parallax storytelling and feels cramped on phones.

## Technical Decisions
- **Location & Stack:** Self-contained Vite 8 + Svelte 5 + Tailwind CSS v4 app in `website/`, reusing root dependencies, root `public/splash-wave-grid.js`, and root `svelte.config.js`.
- **Routing:** Clean History API routes (`/`, `/walkthrough`, `/features`, `/download`) with `website/dist/404.html` copied from `website/dist/index.html` for GitHub Pages SPA routing.
- **Loading Screen (`#app-splash`):** Exact HTML/CSS/SVG/Wave Grid from root `index.html`. Pre-paint `theme-bootstrap.js` prevents theme flash. Plays once per browser session (~1.35s, click/key to skip, instant under `prefers-reduced-motion: reduce`). Footer includes a subtle "Replay intro" control.
- **Theming:** Exact Dark & Light tokens from `src/app.css`, persisted under `localStorage['sandbox-it-web-theme']`, defaulting to OS `prefers-color-scheme`. Toggling updates CSS tokens, dynamic SVG favicon, WebGL Wave Grid colors, and swaps all screenshots between `/screenshots/dark/` and `/screenshots/light/`.
- **Screenshots:** Reproducible Playwright script (`e2e/capture-screenshots.spec.ts`, `pnpm website:screenshots`) booting the real desktop frontend against rich mocked IPC fixtures and saving 11 screens × 2 themes = 22 PNGs under `website/public/screenshots/{dark,light}/`.
- **7-Tab Explorer:** Interactive replica of Sandbox-It's own profile header & horizontal tab bar showing real screenshots + 3 plain-English bullets per tab, with full ARIA tablist keyboard navigation and a quiet note on optional Expert mode.
- **Download Page:** OS-auto-detected tabs (`Linux`, `macOS`, `WSL2`). Linux shows x86_64 AppImage (recommended, signed auto-updates), x86_64 & ARM64 `.deb`, x86_64 & ARM64 `.rpm`, and `bwrap`/`socat` note. macOS shows Universal `.dmg`. WSL2 shows `.deb`/AppImage plus `/mnt/wslg` & host inference note. AUR is omitted.
- **CI/CD:**
  - `.github/workflows/deploy-website.yml`: Triggered via `workflow_run` when the `release` workflow succeeds (runs on `main` so GitHub's default `github-pages` environment rules accept it without blocking `v*` tags), plus manual `workflow_dispatch`. Resolves the latest published GitHub Release tag and exact asset URLs at build time (falling back to `package.json` + verified filename template locally).
  - `.github/workflows/test.yml`: Runs `pnpm website:check && pnpm website:build` on pull requests.

## What's Left to the Builder
- Friendly, concise copywriting polish matching the approachable tone.
- Parallax speed tuning, reveal delays, and spacing refinements after visual QA at 1280px and 390px in Dark & Light modes.
- Internal component breakdown inside `website/src/`.

## One-Time GitHub Pages & DNS Setup (Manual)
1. GitHub repository **Settings → Pages → Source**: select **GitHub Actions**.
2. Set **Custom domain** to `sandbox-it.sudo.systems`.
3. Add a DNS `CNAME` record pointing `sandbox-it.sudo.systems` → `bramvanoploo.github.io`.
4. Enable **Enforce HTTPS** once DNS propagates.
