---
name: release-bugfix
description: Use when the user asks to cut a bugfix release or tag a patch version. Ensures changes are committed and pushed on a feature or bugfix/patch branch, bumps the patch version, then enforces the order branch → docs & website → merge into development → MR to main → green pipelines → explicit confirmation → tag, release & verify website deploy. Every release must have full release notes; the body is verified after the pipeline publishes.
---

# Bugfix release flow

Run the steps in order. Never reorder, never skip a gate. Step 5 is mandatory even if the user already said "cut the release" earlier. Code review is done manually by the user, not part of this skill.

## 0. Branch & Version

First check the current branch (`git branch --show-current`). Never commit directly on `development` or `main`. If you are on `development`, `main`, or a detached HEAD, create and switch to the most appropriate branch for the changes made (`feat/<name>` for features, `fix/<name>` or `bugfix/<name>` for patches/bugfixes) before committing.

This is a bugfix release: bump the patch component (X.Y.Z → X.Y.(Z+1)). Propose the next version and confirm it with the user before editing. Bump all four spots: `package.json`, `src-tauri/tauri.conf.json`, `src-tauri/Cargo.toml`, and the `sandbox-it` entry in `src-tauri/Cargo.lock`. Verify with `cargo metadata --offline --format-version 1` in `src-tauri`.

## 1. Docs & Website

1. Update README and `docs/` to match the changes (scope rules, new features, version references).
2. **Website copy & translations:** Inspect `git log <prev-tag>..HEAD` / diff for any user-facing feature, preset, platform, security-model, or catalog changes. If anything user-facing changed, update `website/src/lib/i18n/en.ts`, keep all 13 locale files under `website/src/lib/i18n/locales/` in parity (`zh`, `hi`, `es`, `ar`, `fr`, `bn`, `pt`, `nl`, `sv`, `fi`, `it`, `de`, `ja`), and update `website/scripts/seo.ts` if route descriptions or keywords changed.
3. **Website screenshots (when UI changed):** Check `git diff --name-only <prev-tag>..HEAD -- src/ index.html public/`. If desktop UI components, tabs, wizard, theme, or visuals changed, update fixtures in `e2e/capture-screenshots.spec.ts` if needed and run `pnpm website:screenshots` to refresh all 22 Dark & Light screenshots in `website/public/screenshots/{dark,light}/`. Visually spot-check at least one updated dark & light screenshot.
4. **Social card version sync (every release):** After bumping `package.json` in Step 0, ALWAYS run `pnpm website:og` so `website/public/og-image.png` reflects the new `vX.Y.Z` (and any refreshed hero screenshot). Splash version, `/download` links, JSON-LD `softwareVersion`, and `sitemap.xml` `lastmod` update automatically at build time.
5. Commit all changes (code, version bump, docs, and website updates/screenshots/OG card) on that feature or bugfix/patch branch and push it (`git push -u origin <branch>`).

## 2. Merge into development

Merge the pushed feature or bugfix/patch branch into `development`. If `main` has diverged, merge `origin/main` into `development`, resolve, and run the full gates (`cargo test` in `src-tauri`, `pnpm test`, `pnpm check`, `pnpm website:check`, and `pnpm website:build` in the repo root) before pushing `development`. After the merge, remove the feature/bugfix/patch branch locally and on origin (`git branch -d <branch> && git push origin --delete <branch>`) — the work lives on in `development`.

## 3. MR to main

Open a PR `development` → `main` with the release notes in the body. Wait until the PR checks are green (`gh pr checks`).

## 4. Merge the MR, wait for main

Merge the PR once green, then wait for the `main` pipeline (push event, all tests): `gh run list --branch main --limit 1`.

## 5. Confirm (mandatory)

Ask the user explicitly (using your question tool if available): release vX.Y.Z now? A previous "cut the release" message does NOT count — ask again here. Never tag or release without an explicit yes.

## 6. Tag, release & verify website deploy

Tag the `main` tip, not development: `git tag vX.Y.Z && git push origin vX.Y.Z`. Create the release with full notes right after (`gh release create vX.Y.Z --title vX.Y.Z --notes-file <notes>`) so the tag-triggered `release.yml` pipeline finds it and attaches assets: deb/rpm/AppImage (x86_64), deb/rpm (arm64), universal app/dmg (macOS). Every release must carry complete release notes — summarize what changed (`git log <prev-tag>..<tag>`), never ship an empty body. `tauri-action` overwrites the body on publish, so after `gh run watch` finishes, verify the notes survived: `gh release view vX.Y.Z --json body --jq .body` — if empty, restore with `gh release edit vX.Y.Z --notes-file <notes>`.

Once `release.yml` succeeds, verify `.github/workflows/deploy-website.yml` triggered automatically via `workflow_run` and completed cleanly:
- Check `gh run list --workflow deploy-website.yml --limit 1`, then run `gh run watch <id>` if in progress.
- If it did not fire or failed, trigger it explicitly with `gh workflow run deploy-website.yml -f release_version=X.Y.Z` and watch until green.
- Confirm `https://sandbox-it.sudo.systems` serves `vX.Y.Z`.

AUR is manual (`docs/aur.md`) — remind the user, do not do it.

## Common mistakes

- Committing directly to `development` or `main` instead of committing and pushing on a feature or bugfix/patch branch first.
- Tagging `development` before the MR merge — the tag must land on `main` so the release matches released code.
- Releasing without the step-5 confirmation question.
- Bumping without confirming the version number with the user.
- Shipping a release with an empty body: `tauri-action` overwrites the notes on publish — verify the body after the pipeline finishes and restore it if empty.
- Skipping `pnpm website:og` after bumping `package.json` (leaves a stale version inside the social preview card) or skipping `pnpm website:screenshots` when desktop UI changed.
- Updating only `website/src/lib/i18n/en.ts` without syncing all 13 locale files under `website/src/lib/i18n/locales/` (caught by `pnpm test`).
- Finishing Step 6 without verifying the `Deploy Website` workflow succeeded on `https://sandbox-it.sudo.systems`.
