---
name: release-bugfix
description: Use when the user asks to cut a bugfix release or tag a patch version. First bumps the patch version, then enforces the order docs → feature into development → MR to main → green pipelines → explicit confirmation → tag and release.
---

# Bugfix release flow

Run the steps in order. Never reorder, never skip a gate. Step 5 is mandatory even if the user already said "cut the release" earlier. Code review is done manually by the user, not part of this skill.

## 0. Version

This is a bugfix release: bump the patch component (X.Y.Z → X.Y.(Z+1)). Propose the next version and confirm it with the user before editing. Bump all four spots: `package.json`, `src-tauri/tauri.conf.json`, `src-tauri/Cargo.toml`, and the `sandbox-it` entry in `src-tauri/Cargo.lock`. Verify with `cargo metadata --offline --format-version 1` in `src-tauri`.

## 1. Docs

Update README and `docs/` to match the changes (scope rules, new features, version references). Commit bump + docs on the feature branch and push it.

## 2. Merge into development

Merge the feature branch into `development`. If `main` has diverged, merge `origin/main` into `development`, resolve, and run the full gates (`cargo test` in `src-tauri`, `pnpm test` and `pnpm check` in the repo root) before pushing `development`.

## 3. MR to main

Open a PR `development` → `main` with the release notes in the body. Wait until the PR checks are green (`gh pr checks`).

## 4. Merge the MR, wait for main

Merge the PR once green, then wait for the `main` pipeline (push event, all tests): `gh run list --branch main --limit 1`.

## 5. Confirm (mandatory)

Ask the user explicitly (using your question tool if available): release vX.Y.Z now? A previous "cut the release" message does NOT count — ask again here. Never tag or release without an explicit yes.

## 6. Tag and release

Tag the `main` tip, not development: `git tag vX.Y.Z && git push origin vX.Y.Z`. Create the release with notes right after (`gh release create vX.Y.Z --title vX.Y.Z --notes ...`) so the tag-triggered `release.yml` pipeline finds it and attaches assets: deb/rpm/AppImage (x86_64), deb/rpm (arm64), universal app/dmg (macOS). Watch it finish with `gh run watch`. AUR is manual (`docs/aur.md`) — remind the user, do not do it.

## Common mistakes

- Tagging `development` before the MR merge — the tag must land on `main` so the release matches released code.
- Releasing without the step-5 confirmation question.
- Bumping without confirming the version number with the user.