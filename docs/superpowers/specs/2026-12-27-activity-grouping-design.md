# Activity grouping

## Intent and why

A long Activity log repeats the same target many times — one row per recorded entry. People
reviewing denials want identical events collapsed into one row with a count, expandable to the
individual events, with the allow/block action kept on the group row. Purely presentational.

## Goals

- Collapse identical entries into one group row with a counter (total events).
- Expand a group row to see its individual events with their timestamps.
- Allow/block buttons only on the group row, never on grouped entries.
- Groups visually distinct from grouped entries in a long list.

## Non-goals

- No backend changes — the Rust store keeps its existing consecutive coalescing.
- No changes to the outcome/kind/keyword filters, tray counts, or clear.
- No merging across different targets, reasons, or outcomes.

## Constraints found in the code

- The backend already coalesces *consecutive* identical events (same outcome, kind, target,
  reason, readBlocked) within a 5 s window into one entry with `count`/`lastSeen`
  (`src-tauri/src/activity.rs`). Separate rows for the same target are what the window and
  interleaving left behind.
- `filterAndSortActivity` (`src/lib/api/sessions.ts`) filters + sorts entries; grouping is a new
  step after it, so filters keep working per entry.
- The Allow/Block handlers act per target (`applyRule`, `allowPath` use `entry.target`), so a
  group-level button is equivalent to the row-level one.
- The list currently keys rows by `entry.id`; groups need a stable key — the group signature.

## Approaches

1. **Group in the Rust store** (merge globally, drop the window). Rejected: changes the data
   model, tray counts and the event stream for a presentational need.
2. **Frontend grouping in ActivityTab over the filtered list.** Picked — presentational only,
   no backend churn, fully reversible.
3. **Widen the backend coalesce window.** Rejected: still merges only consecutive events, and
   expansion to individual events needs the UI work anyway.

## Design

- `groupActivity(entries, newestFirst)` in `sessions.ts`: group by signature
  `outcome|kind|target|reason|readBlocked` (the backend's coalesce signature). Each group
  carries its members (time-ordered), total count = sum of member `count`s, `lastSeen` = newest
  member, and display/button fields taken from the newest member. Groups ordered by `lastSeen`
  per `newestFirst`.
- `ActivityTab.svelte` renders groups; an `expanded` SvelteSet keyed by signature toggles a
  group. Group row keeps the current row look plus a chevron; expanded children are indented and
  muted with each event's time — no buttons on children.
- Allow/Block (network) and the file grants (Allow read / Allow write / Allow read and write, chosen per row state) stay on the group row only.
- Show-more slices groups (same VISIBLE_STEP), footer reports groups.

## Left to the builder

- Exact indent/mute styling within the existing Tailwind tokens.
- Child rows show their own ×count when a coalesced member has count > 1.