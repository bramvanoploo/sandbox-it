# macOS universal installer in the release pipeline

## Intent

Ship a macOS installer with every GitHub release, covering both Apple Silicon
and Intel Macs, attached to the same release as the Linux deb/rpm/AppImage.

## Goals

- One macOS build per tag producing `.app` + `.dmg` attached to the release.
- Both architectures in a single artifact (universal binary).

## Non-goals

- Code signing / notarization (unsigned builds → Gatekeeper warning on first
  launch; signing needs a Developer ID cert and was out of scope from the
  start).
- Running tests on macOS (the test job stays Linux-only).
- Windows.

## Constraints

- GitHub retired the Intel (`macos-13`) runner; native x86_64 macOS CI is a
  dead end (Intel support ends fall 2027). Everything builds on `macos-latest`
  (arm64).
- The runtime has a real macOS backend (Seatbelt/`sandbox-exec`), so the macOS
  build is a supported target, not a hollow shell.
- The sidecar is `bun build --compile`; Bun cross-compiles to `bun-darwin-x64`
  and `bun-darwin-arm64` from any host. The Linux `apply-seccomp` copy in
  `build-sidecar.sh` is already guarded to Linux.
- Tauri universal builds (`--target universal-apple-darwin`) require both
  rustup targets (`aarch64-apple-darwin`, `x86_64-apple-darwin`) and a sidecar
  named after the universal triple (`srt-sidecar-universal-apple-darwin`).

## Approaches

1. **Universal binary (chosen)** — one job on `macos-latest`, universal
   target, sidecar compiled for both darwin triples. One `.dmg` covers both
   arches; no dependence on disappearing Intel runners. Trade-off: one larger
   artifact.
2. Two separate `.dmg`s (x86_64 cross-compiled from the arm runner) — matches
   "x86-64 and arm64" literally, but more build time, more artifacts, and the
   x86_64 row is a cross-build anyway. Rejected: universal is how macOS apps
   ship both arches and Tauri supports it first-class.

## How

- `.github/workflows/release.yml`: add a `macos-latest` matrix row with
  `tauri_args: '--target universal-apple-darwin'`; Linux rows keep empty args.
  Pass `args: ${{ matrix.tauri_args }}` to `tauri-action`. Guard the
  Linux-apt step with `if: startsWith(matrix.runner, 'ubuntu')`; add a
  `rustup target add aarch64-apple-darwin x86_64-apple-darwin` step guarded
  to `matrix.runner == 'macos-latest'`.
- `scripts/build-sidecar.sh`: on macOS, compile the sidecar for both darwin
  triples (`bun-darwin-x64`, `bun-darwin-arm64`), `lipo` them into
  `srt-sidecar-universal-apple-darwin`, and ad-hoc `codesign` each output
  (bun's appended payload invalidates bun's signature; arm64 refuses
  unsigned binaries).
- `src-tauri/tauri.macos.conf.json`: override `bundle.resources` to drop the
  Linux-only `binaries/vendor/**/*` glob (missing dir → `GlobPathNotFound`).
- No change to `tauri.conf.json` (`targets: "all"` yields app+dmg on macOS;
  `icon.icns` already listed).

## Left to the builder / known limits

- Bun's real macOS floor is above Tauri's default `minimumSystemVersion`
  (10.13); left at default, noted as a limit.
- The universal macOS build itself can only be verified on the first tag push
  (no macOS runner here); locally verifiable: bun darwin cross-compile, YAML
  parse, `bash -n`.

## Status update

- Verified live on Intel x86_64 macOS 15.8.4 (Sequoia): `scripts/build-sidecar.sh` embeds the runtime version from `../sandbox-runtime/package.json` via `--define process.env.SRT_EMBEDDED_VERSION`, builds both `x86_64` and `aarch64`, `lipo`s them into `srt-sidecar-universal-apple-darwin`, ad-hoc signs cleanly, and passes Seatbelt smoke testing.
- CI test coverage is no longer Linux-only: `.github/workflows/test.yml` runs tests on both Ubuntu and `macos-15-intel`.