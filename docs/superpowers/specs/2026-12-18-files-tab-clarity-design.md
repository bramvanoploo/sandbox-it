# Files tab clarity & typed entries — design

## Intent

The expert "Exact path" switch in Files & folders is incomprehensible to non-technical users (the
owner couldn't explain it without reading the runtime spec), and the four sections only accept
folder-picker picks — typed files and wildcard patterns are impossible in the GUI even though the
runtime accepts any string in every list.

## Goals

1. The switch reads **"Exact match"**; the expert card gains one plain sentence: off = wildcards in
   the path match many paths, on = this path only, exactly as typed; the switch carries a tooltip.
2. All four sections accept typed text (folders, files, wildcards): an `Input` + Add button per
   section alongside the existing folder picker. Entries dedupe by path (`entryPath`).
3. One hint line where wildcards belong: Hidden / Visible even if hidden.

## Non-goals

- No platform-specific validation of wildcards (Linux skips globs in write lists, macOS expands
  them; the runtime already decides — mapping it in the GUI would re-implement policy).
- No change to the stored profile shape, to child mode, or to the other three tabs.
- No new dependencies.

## Approaches considered

- Switch clarity: (a) rename + one-line hint + tooltip [chosen]; (b) per-row "Pattern / Exact"
  segmented control — more explicit but doubles row chrome.
- Typed entries: (a) accept everywhere, hint where wildcards apply [chosen]; (b) reject wildcards in
  Can edit / Can't edit with saveError — puts a Linux-specific rule in the GUI.

## What changes

`src/lib/components/tabs/FilesTab.svelte` only: switch label/tooltip, one hint line in the expert
card, per-section text input + Add (reusing the existing `addFolder` logic with the typed value),
and a wildcards hint in the Hidden / Visible sections. Copy in the plain voice of the current tab.