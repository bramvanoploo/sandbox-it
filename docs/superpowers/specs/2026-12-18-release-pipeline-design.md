# Release pipeline & packaging design

Date: 2026-12-18
Status: approved by Bram (verbal, in conversation)

## Intent

Automate releases: pushing a `v*` tag runs the test suite, and only when
tests pass, builds Linux bundles for x86-64 and arm64 and attaches them to
the GitHub release. Also prepare everything needed for an AUR listing
(PKGBUILD + .SRCINFO + submit/update instructions).

## Goals

- Tag `v*` → tests → deb + rpm + AppImage for x86-64 and arm64, attached to
  the GitHub release.
- Artifact names follow the standard conventions per format (Tauri defaults
  already do: `sandbox-it_<ver>_amd64.deb`, `sandbox-it-<ver>.x86_64.rpm`,
  `sandbox-it_<ver>_x86_64.AppImage`) — no renaming step.
- `aur/PKGBUILD` + `aur/.SRCINFO` in-repo, plus `docs/aur.md` instructions.
  Bram submits to AUR manually (account + SSH key required); name
  `sandbox-it` confirmed free on AUR.

## Non-goals

- Flatpak (blocked on the nested-sandboxing design decision).
- Bundle signing / updater keys.
- Push/PR test workflow (release-only, as requested).
- Version bumps or tagging — Bram does those; the pipeline only reacts.

## Constraints found in recon

- Sidecar (`srt-sidecar`) is built from `sandbox-runtime` source
  (`scripts/build-sidecar.sh`). The npm tarball of
  `@bramvanoploo/sandbox-runtime@0.9.4` does NOT contain `src/cli.ts`, so
  builds must check out the runtime repo. Both repos are PUBLIC →
  `bramvanoploo/sandbox-runtime` checkout works in CI and as an AUR source.
- Runtime pinned at tag `v0.9.4` for the AUR package.
- arm64: GitHub native arm64 runners (`ubuntu-24.04-arm`) are free for
  public repos → build arm64 natively, no cross-toolchain.
- Runtime file layout (verified): binary `/usr/bin/sandbox-it`, resources
  root `/usr/lib/sandbox-it/` on Linux deb/rpm. App looks for sidecar next
  to the exe (`/usr/bin/srt-sidecar` candidate), `apply-seccomp` under
  `<resource_dir>/binaries/vendor/seccomp/<arch>/`, `catalog.db` under
  `<resource_dir>/resources/`. PKGBUILD mirrors this layout.
- Test job needs Tauri Linux deps (webkit2gtk etc.) for `cargo test`.

## Approaches considered

- **Build in CI (chosen)**: tag → test → matrix build → upload assets.
  Standard for Tauri projects via `tauri-action`; gives both arches
  natively; reproducible from the tagged commit.
- Build locally, upload assets by hand: rejected — arm64 needs a
  cross-toolchain on an x86_64 laptop, not reproducible, and AUR builds
  from source anyway so prebuilt assets gain nothing there.

## Decided

- Trigger: tag push `v*`. `tauri-action` builds all Linux targets and
  uploads/creates the release for that tag.
- Matrix: `x86_64` on `ubuntu-latest`, `aarch64` on `ubuntu-24.04-arm`.
  No `--target` needed (host = target on native runners).
- CI steps per build job: install Linux deps → checkout runtime into
  `SANDBOX_RUNTIME_DIR` → `pnpm install` → `pnpm build:sidecar` →
  `tauri-action`.
- AUR PKGBUILD: source = sandbox-it release tarball + sandbox-runtime
  `v0.9.4` tarball; builds sidecar (bun), catalog.db, frontend, cargo
  release binary; installs to the deb-equivalent layout. `license=('GPL-2.0')`.
  depends: webkit2gtk-4.1, gtk3, libappindicator-gtk3, bubblewrap, socat,
  hicolor-icon-theme. makedepends: rust, bun, pnpm.

## Left to the builder

- Exact workflow YAML (steps, versions of actions, caching).
- PKGBUILD internals and .SRCINFO generation.
- Content of `docs/aur.md`.
- Verifying the workflow/PKGBUILD as far as possible locally.