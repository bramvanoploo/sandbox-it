# macOS Universal Installer Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Attach a universal macOS `.app` + `.dmg` (x86_64 + arm64 in one artifact) to every GitHub release, built on a single `macos-latest` runner.

**Architecture:** `build-sidecar.sh` gains a macOS branch that cross-compiles the bun sidecar for both darwin triples; the release workflow gains a `macos-latest` matrix row passing `--target universal-apple-darwin` to `tauri-action`.

**Tech Stack:** GitHub Actions, `tauri-apps/tauri-action@v1`, Bun `--compile --target`, rustup dual targets.

**Spec:** `docs/superpowers/specs/2026-12-18-macos-universal-design.md`

## Global Constraints

- One macOS artifact row: runner `macos-latest` (arm64); no Intel runner (retired).
- Universal target string is exactly `universal-apple-darwin`.
- Sidecar triples must be exactly `srt-sidecar-x86_64-apple-darwin` and `srt-sidecar-aarch64-apple-darwin` under `src-tauri/binaries/`.
- Linux rows and the AUR package are unchanged; test job stays Linux-only.
- No signing/notarization; `minimumSystemVersion` left at Tauri default.

## Review Focus

- Missing sidecar triple → tauri bundler fails loudly at build time; naming above is pinned by Task 1's verification.
- Linux apt step running on a macOS runner → guarded by `if` in Task 2.
- Unsigned build → Gatekeeper warning on first launch (known, accepted; not testable here).
- Bun's real macOS floor above Tauri default 10.13 → accepted limit, no test.

---

### Task 1: `build-sidecar.sh` macOS branch

**Files:**
- Modify: `scripts/build-sidecar.sh`

**Interfaces:**
- Produces: on macOS, `src-tauri/binaries/srt-sidecar-x86_64-apple-darwin` and `src-tauri/binaries/srt-sidecar-aarch64-apple-darwin`; on Linux, unchanged host-triple output.

- [ ] **Step 1: Smoke-test bun darwin cross-compile on this Linux host**

Run:
```bash
bun build --compile --target=bun-darwin-arm64 ../sandbox-runtime/src/cli.ts --outfile /tmp/opencode/srt-darwin-arm64 && file /tmp/opencode/srt-darwin-arm64
```
Expected: exit 0, `file` reports a MachO 64-bit arm64 executable. (Same for `bun-darwin-x64`.) If bun refuses to cross-compile to darwin from Linux, stop and report — the design depends on it.

- [ ] **Step 2: Add the macOS branch**

In `scripts/build-sidecar.sh`, keep the existing host-triple build for non-Darwin, and for `OS_NAME == "Darwin"` build both triples instead:
```bash
if [[ "$OS_NAME" == "Darwin" ]]; then
  for pair in "x86_64-apple-darwin bun-darwin-x64" "aarch64-apple-darwin bun-darwin-arm64"; do
    set -- $pair
    bun build --compile --target="$2" "$CLI_ENTRY" --outfile "$BINARIES_DIR/srt-sidecar-$1"
    chmod +x "$BINARIES_DIR/srt-sidecar-$1"
  done
else
  bun build --compile "$CLI_ENTRY" --outfile "$OUT_BIN"
  chmod +x "$OUT_BIN"
fi
```
The existing Linux seccomp block stays as-is (already guarded to Linux).

- [ ] **Step 3: Verify**

Run: `bash -n scripts/build-sidecar.sh` (exit 0) and re-run the Linux host build once (`SANDBOX_RUNTIME_DIR=../sandbox-runtime ./scripts/build-sidecar.sh`) to confirm the Linux path is untouched.

- [ ] **Step 4: Commit**

```bash
git add scripts/build-sidecar.sh && git commit -m "build: cross-compile sidecar for both darwin triples on macOS"
```

### Task 2: Workflow macOS matrix row

**Files:**
- Modify: `.github/workflows/release.yml`

**Interfaces:**
- Consumes: Task 1's two darwin sidecar triples (produced by the same `Build sidecar` step now running on the mac runner).
- Produces: `.app` + `.dmg` uploaded to the existing release by `tauri-action`.

- [ ] **Step 1: Extend the matrix and guard Linux-only steps**

In the `build` job:
- Add `tauri_args: ''` to both ubuntu rows and a new row `- runner: macos-latest` with `tauri_args: '--target universal-apple-darwin'`.
- Guard the `Install Linux dependencies` step: `if: startsWith(matrix.runner, 'ubuntu')`.
- Add after it: `rustup target add x86_64-apple-darwin` with `if: !startsWith(matrix.runner, 'ubuntu')`.

- [ ] **Step 2: Pass args to tauri-action**

Add `args: ${{ matrix.tauri_args }}` under the `tauri-apps/tauri-action@v1` `with:` block.

- [ ] **Step 3: Verify YAML**

Run: `python3 -c "import yaml;yaml.safe_load(open('.github/workflows/release.yml'))"` → exit 0. Re-read the build job to confirm the mac row has the sidecar/npm steps (shared) and no apt step.

- [ ] **Step 4: Commit**

```bash
git add .github/workflows/release.yml && git commit -m "ci: universal macOS app+dmg on macos-latest"
```

---

The universal macOS build itself is only verifiable on the first tag push (no macOS runner locally); report that as the residual risk.