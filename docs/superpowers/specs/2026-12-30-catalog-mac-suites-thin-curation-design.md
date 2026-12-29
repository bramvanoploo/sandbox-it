# Catalog: macOS suites + curation of thin popular entries — Design

Date: 2026-12-30
Status: approved by human partner ("Do it")

## Intent

Extend the app catalog in two directions, both following patterns already validated in the
privacy/big-tech work (`docs/superpowers/specs/2026-12-29-catalog-privacy-bigtech-design.md`):

1. Add the popular **macOS suites** that are entirely missing (only Safari has an Apple entry):
   Final Cut Pro, Logic Pro, GarageBand, iMovie, Photos, and the iWork trio (Pages/Numbers/Keynote).
2. **Curate four popular apps** that currently exist only as thin generated entries (binary matcher,
   no tuned defaults): Darktable, RawTherapee, MuseScore, LosslessCut.

## Goals

- macOS suites as bundle-id entries, mirroring the Adobe/Office pattern (macOS-only matchers).
- Curated entries get correct matchers (flatpak/bundle where they exist) and tuned `own_data_dirs`
  where the auto-derivation (`derive_own_data_dirs`, case-sensitive, name-shaped only) misses.
- Keep the 9 categories; iWork goes to `productivity-chat` (matches MS Office placement).

## Non-goals

- No new category (the photo-in-`video-creative` lump stays; splitting it is a bigger change).
- No Linux-native replacements for mac-only suites.
- Optional extras (Mail, Calendar, Notes) are out of scope unless requested.

## Approaches considered

- **A (chosen):** bundle-id entries for mac suites + move the 4 thin entries from `generated/` to
  curated with defaults. Reuses the validated pattern; no new code.
- **B:** leave thin entries as generated. Rejected — they ship untuned, inconsistent with the
  out-of-box-usability goal of the audit.

## Entry tables

macOS suites (bundle-id only, `tier=curated`, `app_type=gui`):

| id | name | category | bundle_ids |
|----|------|----------|------------|
| final-cut-pro | Final Cut Pro | video-creative | `com.apple.finalcutpro` |
| logic-pro | Logic Pro | audio-production | `com.apple.logic.pro` |
| garageband | GarageBand | audio-production | `com.apple.garageband` |
| imovie | iMovie | video-creative | `com.apple.iMovie` |
| photos | Photos | desktop-utility | `com.apple.photos` |
| pages | Pages | productivity-chat | `com.apple.iWork.Pages` |
| numbers | Numbers | productivity-chat | `com.apple.iWork.Numbers` |
| keynote | Keynote | productivity-chat | `com.apple.iWork.Keynote` |

Curated moves (from `generated/`, add matchers + defaults as verified):

| id | category | notes |
|----|----------|-------|
| darktable | video-creative | flatpak `org.darktable.Darktable`; config `~/.config/darktable` is derivation-covered |
| rawtherapee | video-creative | binary `rawtherapee`; config dir derivation-covered if lowercase |
| musescore | audio-production | flatpak `org.musescore.MuseScore`; versioned `~/.config/MuseScore3/4` is NOT derivation-covered → `own_data_dirs` |
| losslesscut | video-creative | Electron; config dir case (`LosslessCut`) likely NOT derivation-covered → `own_data_dirs` |

## Left to the builder

- Confirm exact bundle IDs and data-dir paths during the build (spot-check; Linux host cannot
  ground-truth macOS bundle IDs or installed-app dirs — same caveat as Adobe/Office). Flag anything
  unverifiable.
- Flatpak/bundle matchers for the 4 curated entries, only where they exist upstream.

## Verification

`pnpm catalog:validate` + `pnpm test:catalog` green; `pnpm catalog:build` rebuilds `catalog.db`.