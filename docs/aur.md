# AUR submission and updates

The AUR listing is built from `aur/PKGBUILD` + `aur/.SRCINFO` in this repo.
AUR builds from source on the builder's machine (no prebuilt binaries), with
`@bramvanoploo/sandbox-runtime` pinned to tag `v0.10.0`.

## Prerequisites (one-time)

1. An AUR account: <https://aur.archlinux.org/signup>
2. An SSH key added to the account (AUR account → SSH Keys).

## One-time submission

1. Wait for the first GitHub release (`v0.2.0`) to exist.
2. Compute the release tarball checksum:
   `curl -sL https://github.com/bramvanoploo/sandbox-it/archive/refs/tags/v0.2.0.tar.gz | sha256sum`
3. In `aur/PKGBUILD`, replace the first `sha256sums` entry (`SKIP`) with that hash.
4. Regenerate `.SRCINFO`: `cd aur && makepkg --printsrcinfo > .SRCINFO`
5. Clone and push:
   ```bash
   git clone ssh://aur@aur.archlinux.org/sandbox-it.git
   cp /path/to/sandbox-it/aur/PKGBUILD /path/to/sandbox-it/aur/.SRCINFO sandbox-it/
   cd sandbox-it && git add -A && git commit -m "Initial release: v0.2.0" && git push
   ```

## Per-release update

1. Bump versions everywhere (see Version sync below), tag `vX.Y.Z`, push the tag.
2. In `aur/PKGBUILD`: set `pkgver=X.Y.Z`, reset `pkgrel=1`, and replace both
   source URLs + checksums (app tarball for the new tag; the runtime pin only
   changes when `v0.10.0` is bumped — then also update the npm tarball source
   and its checksum to the matching `@bramvanoploo/sandbox-runtime` version).
3. Regenerate `.SRCINFO`: `cd aur && makepkg --printsrcinfo > .SRCINFO`.
4. Commit the changed `aur/` files, push the AUR repo.

## Version sync

Tag `vX.Y.Z` requires these to all read `X.Y.Z`:

- `src-tauri/tauri.conf.json` → `version`
- `src-tauri/Cargo.toml` → `version`
- `package.json` → `version`
- `aur/PKGBUILD` → `pkgver`

The `sandbox-runtime` source URLs and sha256sums in `aur/PKGBUILD` + `aur/.SRCINFO` are not tag-synced: bump them whenever the runtime pin moves, independently of `pkgver` (regenerate `.SRCINFO`).

The CI release workflow does not bump anything; it only reacts to the tag.

## Testing locally

```bash
makepkg -si          # build, install, run
# clean chroot (recommended before AUR pushes):
devtools  # then: extra-x86_64-build
```

Note: the PKGBUILD strips `-flto=auto` from `CFLAGS` because rust-lld cannot
link the fat LTO objects that flag produces for the bundled SQLite — do not
remove that line.