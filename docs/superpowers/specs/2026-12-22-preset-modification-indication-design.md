# Preset Modification Indication — Design

Date: 2026-12-22 · Status: approved by human partner (chat, 2026-12-22) · Branch: `feat/preset-modification-indication` (from `development`)

## Intent & why

Once a profile is tuned past its preset, the Overview tab stops showing which preset it came from
(`isActive` requires `!customized && !customPresetId`), and the "Save as custom preset" card says
changes exist without naming them. The user loses the thread: which preset is selected, what
exactly differs, and whether the tweaks happen to equal another preset.

## Goals

1. The selected preset entry in the "Protection level" block stays selected after changes, with a
   clear indication that the profile differs from it.
2. If the current sandbox equals another preset of the category exactly, that preset is the
   selected one instead.
3. The "Save as custom preset" card lists every modification vs that preset — names plus values
   (toggles "off → on", lists the added/removed entries, truncated with "+N more").

## Non-goals

- No persistence of the detected match (`presetId` stays as stored; display only).
- No changes to the per-tab Modified/reset behaviour, the save flow, or the Rust side.
- No diff of runtime-resolved config; the diff target stays `profile.sandbox` vs baseline.

## Constraints

- `diffSandbox` is the single source for "what changed", including inference-loopback
  normalization; the match detection and the change list both reuse it.
- Preset configs come from the existing `get_preset_baseline` command (pure, no I/O).

## Approaches considered

1. **Fetch every preset config of the category, diff each (chosen).** One extra invoke per preset
   (2–4), all pure. Reuses `diffSandbox` for both the match and the list; no Rust change.
2. New Rust command returning all category configs — rejected: same data, new command, new
   validation surface, no benefit.
3. Compare only against `profile.presetId` — rejected: cannot satisfy "unless the changes match
   one of the other presets exactly".

## Design

- `App.svelte`: alongside the existing baseline fetch, load `Record<presetId, SandboxRuntimeConfig>`
  for the selected category's presets and pass it to `OverviewTab`.
- `OverviewTab`: selected entry = the category preset whose config diffs empty against
  `profile.sandbox` (inference picks normalized); otherwise `profile.presetId` when no custom
  preset is applied. That entry keeps the primary border and gains an amber "Modified · N" pill
  when `changed.size > 0`. When a custom preset is applied, no built-in entry is highlighted
  unless it matches exactly (the custom preset card already shows Active).
- `preset-diff.ts`: `describeChanges(current, baseline, inferenceEntries)` →
  `{ area, label, detail }[]`, labels matching the tab wording (Files / Network / Hardware /
  Credentials). Toggles render "off → on"; lists render "+a, −b" with a "+N more" cap.
- Save card renders that list above the name input; the card still only appears when something
  differs.

## Builder calls

- Pill wording "Modified · N" reuses `ModifiedField`'s amber styling without the reset button.
- List entries capped at 3 per field with "+N more"; values truncated to keep rows short.
- macOS Seatbelt flags and expert-only fields are listed under Hardware/Network like their tabs.

## Tests

- Unit (`preset-diff.test.ts`): toggle and list details, truncation, inference normalization.
- E2E (`e2e/fixtures.ts` + `ui.spec.ts`): fixtures gain category presets and a customized
  profile; assert the Modified pill on the selected entry and the change list in the save card.
- `pnpm check`, `pnpm test`, `pnpm test:e2e` green.

## Docs

- `docs/architecture.md`: frontend line for the Overview tab indication (one sentence).