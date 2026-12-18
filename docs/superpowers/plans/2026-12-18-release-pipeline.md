# Release Pipeline & Packaging Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Tag `v*` runs the test suite, then builds deb/rpm/AppImage for x86-64 and arm64 in CI and attaches them to the GitHub release; AUR listing files (PKGBUILD, .SRCINFO, desktop file, docs) prepared in-repo.

**Architecture:** One GitHub Actions workflow (`release.yml`): `test` job gates everything; a `release` job pre-creates the GitHub release (avoids a create race between matrix jobs); a `build` matrix (x86_64 on `ubuntu-latest`, arm64 on `ubuntu-24.04-arm`) builds the sidecar and runs `tauri-action` which uploads all Linux bundles to the existing release. AUR prep is three files in `aur/` plus `docs/aur.md`.

**Tech Stack:** GitHub Actions, `tauri-apps/tauri-action@v1`, bun, pnpm, Arch `makepkg`.

**Spec:** `docs/superpowers/specs/2026-12-18-release-pipeline-design.md`

## Global Constraints

- Never bump versions or create tags/releases on our own initiative (AGENTS.md). The pipeline only reacts to tags Bram pushes.
- `sandbox-runtime` pinned at tag `v0.9.4` everywhere (CI checkouts + PKGBUILD source). Both repos are public.
- No signing, no Flatpak, no push/PR workflow (out of scope per spec).
- Artifact names stay Tauri defaults (standard per format): `sandbox-it_<ver>_amd64.deb`, `sandbox-it-<ver>.x86_64.rpm`, `sandbox-it_<ver>_x86_64.AppImage` (+ arm64 equivalents).
- Runtime layout the packages must satisfy (verified in `src-tauri/src/sidecar.rs` + Tauri docs): binary `/usr/bin/sandbox-it`, sidecar next to exe (`/usr/bin/srt-sidecar`), resources root `/usr/lib/sandbox-it/` with `binaries/vendor/seccomp/<arch>/apply-seccomp` and `resources/catalog.db`.

## Review Focus

1. Tag pushed with failing tests must produce NO assets — pinned by the `needs:` gate in Task 1 (structure review; not locally testable).
2. Two matrix jobs racing to create the same release — pinned by the pre-creating `release` job in Task 1.
3. arm64 arch mapping (sidecar triple, `apply-seccomp` arch dir `x64|arm64`) — Task 2's makepkg test asserts the host-arch seccomp path; arm64 mapping is the same `case` as `scripts/build-sidecar.sh`.
4. Install layout drifting from the runtime's lookup paths — Task 2's makepkg test asserts exact paths.
5. AppImage bundling on arm64 (linuxdeploy aarch64 support) — verify on first tag push; fallback: arm64 matrix row `args: '--bundles deb,rpm'`.
6. Version drift: tag vs `tauri.conf.json`/`Cargo.toml`/`package.json` vs PKGBUILD `pkgver` — Task 3 documents the sync requirement; Task 2's test uses the current 0.1.0.

---

### Task 1: Release workflow

**Files:**
- Create: `.github/workflows/release.yml`

**Interfaces:**
- Consumes: `scripts/build-sidecar.sh` (expects `SANDBOX_RUNTIME_DIR` env, produces `src-tauri/binaries/srt-sidecar-<triple>` + `src-tauri/binaries/vendor/seccomp/<arch>/apply-seccomp`); pnpm scripts `catalog:build`, `catalog:validate`, `check`, `test`, `test:catalog`.
- Produces: GitHub release for tag `v*` with 6 bundle assets (3 formats × 2 arches).

- [x] **Step 1: Write `.github/workflows/release.yml`** — exact content:

```yaml
name: release

on:
  push:
    tags:
      - 'v*'

permissions:
  contents: write

jobs:
  test:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - uses: actions/checkout@v4
        with:
          repository: bramvanoploo/sandbox-runtime
          ref: v0.9.4
          path: runtime
      - uses: actions/setup-node@v4
        with:
          node-version: 22
      - uses: pnpm/action-setup@v4
        with:
          version: 12
      - uses: oven-sh/setup-bun@v2
        with:
          bun-version: 1.4.5
      - name: Install Linux dependencies
        run: sudo apt-get update && sudo apt-get install -y libwebkit2gtk-4.1-dev build-essential curl wget file libxdo-dev libssl-dev libayatana-appindicator3-dev librsvg2-dev
      - run: pnpm install --frozen-lockfile
      - name: Build sidecar
        run: SANDBOX_RUNTIME_DIR="$GITHUB_WORKSPACE/runtime" ./scripts/build-sidecar.sh
      - name: Frontend tests
        run: |
          pnpm catalog:build
          pnpm catalog:validate
          pnpm check
          pnpm test
          pnpm test:catalog
      - name: Rust tests
        run: cargo test
        working-directory: src-tauri

  release:
    needs: test
    runs-on: ubuntu-latest
    steps:
      - name: Create release if missing
        env:
          GH_TOKEN: ${{ secrets.GITHUB_TOKEN }}
        run: |
          gh release view "$GITHUB_REF_NAME" >/dev/null 2>&1 || gh release create "$GITHUB_REF_NAME" --generate-notes

  build:
    needs: [test, release]
    runs-on: ${{ matrix.runner }}
    strategy:
      fail-fast: false
      matrix:
        include:
          - runner: ubuntu-latest      # x86_64
          - runner: ubuntu-24.04-arm   # arm64; free for public repos
    steps:
      - uses: actions/checkout@v4
      - uses: actions/checkout@v4
        with:
          repository: bramvanoploo/sandbox-runtime
          ref: v0.9.4
          path: runtime
      - uses: actions/setup-node@v4
        with:
          node-version: 22
      - uses: pnpm/action-setup@v4
        with:
          version: 12
      - uses: oven-sh/setup-bun@v2
        with:
          bun-version: 1.4.5
      - name: Install Linux dependencies
        run: sudo apt-get update && sudo apt-get install -y libwebkit2gtk-4.1-dev build-essential curl wget file libxdo-dev libssl-dev libayatana-appindicator3-dev librsvg2-dev
      - run: pnpm install --frozen-lockfile
      - name: Build sidecar
        run: SANDBOX_RUNTIME_DIR="$GITHUB_WORKSPACE/runtime" ./scripts/build-sidecar.sh
      - name: Build bundles and upload to release
        uses: tauri-apps/tauri-action@v1
        env:
          GITHUB_TOKEN: ${{ secrets.GITHUB_TOKEN }}
        with:
          tagName: ${{ github.ref_name }}
```

Notes baked in: `catalog:build` runs before `cargo test` because Rust tests expect `src-tauri/resources/catalog.db` (untracked). `tauri-action` with `tagName` pointing at the pre-existing release only uploads; empty `args` builds all Linux targets from `bundle.targets: "all"` (deb, rpm, AppImage). arm64 runner label `ubuntu-24.04-arm` is free while the repo is public.

- [x] **Step 2: Verify YAML parses**

Run: `python3 -c "import yaml; yaml.safe_load(open('.github/workflows/release.yml'))"`
Expected: no output, exit 0.

- [x] **Step 3: Commit**

```bash
git add .github/workflows/release.yml
git commit -m "ci: release workflow with tests gate and x86_64/arm64 bundle matrix"
```

End-to-end behavior is verified on the first tag push (Bram cuts the tag); watch Review Focus item 5 (arm64 AppImage) on that run.

---

### Task 2: AUR packaging

**Files:**
- Create: `aur/PKGBUILD`
- Create: `aur/sandbox-it.desktop`
- Create: `aur/.SRCINFO` (generated)

**Interfaces:**
- Consumes: repo layout/paths from Review Focus item 3/4; runtime tarball `v0.9.4`.
- Produces: installable `sandbox-it` package for AUR submission.

- [x] **Step 1: Write `aur/sandbox-it.desktop`**

```
[Desktop Entry]
Type=Application
Name=Sandbox-It
Comment=Launch applications inside sandbox profiles
Exec=sandbox-it
Icon=sandbox-it
Terminal=false
Categories=Utility;Security;
Keywords=sandbox;security;bwrap;
```

- [x] **Step 2: Write `aur/PKGBUILD`** — exact content (runtime sum computed in Step 3; app sum filled at first release):

```bash
pkgname=sandbox-it
pkgver=0.1.0
pkgrel=1
pkgdesc="Cross-platform desktop GUI and launcher for @bramvanoploo/sandbox-runtime"
arch=(x86_64 aarch64)
url="https://github.com/bramvanoploo/sandbox-it"
license=(GPL-2.0)
depends=(webkit2gtk-4.1 gtk3 libappindicator-gtk3 bubblewrap socat hicolor-icon-theme)
makedepends=(rust bun pnpm)
source=(
  "$pkgname-$pkgver.tar.gz::$url/archive/refs/tags/v$pkgver.tar.gz"
  "sandbox-runtime-0.9.4.tar.gz::https://github.com/bramvanoploo/sandbox-runtime/archive/refs/tags/v0.9.4.tar.gz"
)
# shortcut: app tarball sum is SKIP until the first v$pkgver release exists; compute and fill before AUR submission
sha256sums=('SKIP' 'FILL_RUNTIME_SUM')

build() {
  export SANDBOX_RUNTIME_DIR="$srcdir/sandbox-runtime-0.9.4"
  cd "$srcdir/$pkgname-$pkgver"
  pnpm install --frozen-lockfile
  ./scripts/build-sidecar.sh
  pnpm catalog:build
  pnpm build
  cd src-tauri && cargo build --release
}

package() {
  cd "$srcdir/$pkgname-$pkgver"
  install -Dm755 src-tauri/target/release/sandbox-it "$pkgdir/usr/bin/sandbox-it"
  install -Dm755 "src-tauri/binaries/srt-sidecar-$(rustc -vV | awk '/^host:/{print $2}')" "$pkgdir/usr/bin/srt-sidecar"
  local seccomp_arch
  case "$(uname -m)" in
    x86_64) seccomp_arch=x64 ;;
    aarch64) seccomp_arch=arm64 ;;
  esac
  install -Dm755 "src-tauri/binaries/vendor/seccomp/$seccomp_arch/apply-seccomp" \
    "$pkgdir/usr/lib/sandbox-it/binaries/vendor/seccomp/$seccomp_arch/apply-seccomp"
  install -Dm644 src-tauri/resources/catalog.db "$pkgdir/usr/lib/sandbox-it/resources/catalog.db"
  install -Dm644 aur/sandbox-it.desktop "$pkgdir/usr/share/applications/sandbox-it.desktop"
  install -Dm644 src-tauri/icons/128x128.png "$pkgdir/usr/share/icons/hicolor/128x128/apps/sandbox-it.png"
}
```

- [x] **Step 3: Compute the runtime tarball sha256 and fill it in**

Run: `curl -sL https://github.com/bramvanoploo/sandbox-runtime/archive/refs/tags/v0.9.4.tar.gz | sha256sum`
Expected: replace `FILL_RUNTIME_SUM` with the hash.

- [x] **Step 4: End-to-end test with real `makepkg`** (this machine is Arch; `makepkg` present)

1. `mkdir -p /tmp/opencode/aur-test`
2. `git archive --format=tar.gz --prefix=sandbox-it-0.1.0/ HEAD -o /tmp/opencode/aur-test/sandbox-it-0.1.0.tar.gz`
3. `curl -sL https://github.com/bramvanoploo/sandbox-runtime/archive/refs/tags/v0.9.4.tar.gz -o /tmp/opencode/aur-test/sandbox-runtime-0.9.4.tar.gz`
4. Copy `aur/PKGBUILD` to `/tmp/opencode/aur-test/PKGBUILD` with both `source` URLs replaced by the local tarball filenames (drop the `::` URL part, keep local names).
5. Run: `makepkg -f --noconfirm` in `/tmp/opencode/aur-test`
   Expected: builds succeed. If a dependency is missing, `sudo pacman -S --needed <pkg>` (system change — tell Bram which ones).
6. Assert layout: `bsdtar -tf sandbox-it-0.1.0-1-x86_64.pkg.tar.zst` must list `usr/bin/sandbox-it`, `usr/bin/srt-sidecar`, `usr/lib/sandbox-it/resources/catalog.db`, `usr/lib/sandbox-it/binaries/vendor/seccomp/x64/apply-seccomp`, `usr/share/applications/sandbox-it.desktop`, `usr/share/icons/hicolor/128x128/apps/sandbox-it.png`.
7. Smoke-run the installed binary is NOT required (GUI app); layout assertion is the test.

- [x] **Step 5: Generate `.SRCINFO` and commit**

Run: `cd aur && makepkg --printsrcinfo > .SRCINFO`
Expected: `.SRCINFO` generated from the PKGBUILD.

```bash
git add aur/PKGBUILD aur/sandbox-it.desktop aur/.SRCINFO
git commit -m "packaging: AUR PKGBUILD, desktop file, SRCINFO"
```

---

### Task 3: AUR documentation

**Files:**
- Create: `docs/aur.md`

**Interfaces:**
- Consumes: Tasks 1–2 outputs.
- Produces: submit/update instructions Bram follows manually.

- [x] **Step 1: Write `docs/aur.md`** covering, in order:
  1. Prereqs: AUR account, SSH key added to the account.
  2. One-time submission: clone `https://aur.archlinux.org/sandbox-it.git`, copy `aur/PKGBUILD` + `aur/.SRCINFO`, commit, push. Note: compute the app tarball sha256 first (the `SKIP` placeholder) — requires the first release to exist.
  3. Per-release update: bump `pkgver`, replace both source URLs/sums (app tarball + runtime pin `0.9.4` when bumped), regenerate `.SRCINFO` (`makepkg --printsrcinfo`), push.
  4. Version sync requirement: tag `vX.Y.Z` requires `tauri.conf.json`, `Cargo.toml`, `package.json` versions = `X.Y.Z` and PKGBUILD `pkgver` = `X.Y.Z` (Bram does all bumps).
  5. Local test: `makepkg -si` (or `extra-x86_64-build` from `devtools` for a clean chroot).
  6. Note that AUR builds from source on the user's machine; runtime is pinned to tag `v0.9.4`.

- [x] **Step 2: Commit**

```bash
git add docs/aur.md
git commit -m "docs: AUR submission and update instructions"
```

---

## Self-review notes

- Spec coverage: workflow (Task 1), AUR files (Task 2), docs (Task 3), naming stays default (Global Constraints), out-of-scope items listed there.
- Task 2 Step 4 is the only real test cycle; Task 1 and Task 3 are config/docs verified by parse/review + first-run observation.
- Names consistent: `srt-sidecar` (plain, next to exe), resource root `/usr/lib/sandbox-it`, runtime pin `v0.9.4`, `tauri-action@v1`.