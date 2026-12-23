export type AutocompleteKeyAction =
  | { kind: 'accept'; value: string; keepOpen: boolean }
  | { kind: 'close' }
  | { kind: 'none' };

/** Pure keydown decision: Tab accepts the first suggestion (keeping the menu open for a trailing slash), Escape closes, everything else is ignored. */
export function autocompleteKeyAction(
  key: string,
  suggestions: string[],
): AutocompleteKeyAction {
  if (key === 'Tab' && suggestions.length > 0) {
    const first = suggestions[0];
    return { kind: 'accept', value: first, keepOpen: first.endsWith('/') };
  }
  if (key === 'Escape') return { kind: 'close' };
  return { kind: 'none' };
}
