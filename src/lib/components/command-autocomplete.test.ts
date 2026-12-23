import { describe, expect, it } from 'vitest';
import { autocompleteKeyAction } from './command-autocomplete';

describe('autocompleteKeyAction', () => {
  it('Tab accepts the first suggestion', () => {
    expect(autocompleteKeyAction('Tab', ['ollama', 'ollama-cloud'])).toEqual({
      kind: 'accept',
      value: 'ollama',
      keepOpen: false,
    });
  });

  it('Tab on a directory suggestion keeps the menu open', () => {
    expect(autocompleteKeyAction('Tab', ['/usr/local/'])).toEqual({
      kind: 'accept',
      value: '/usr/local/',
      keepOpen: true,
    });
  });

  it('Tab with no suggestions does nothing', () => {
    expect(autocompleteKeyAction('Tab', [])).toEqual({ kind: 'none' });
  });

  it('Escape closes the menu', () => {
    expect(autocompleteKeyAction('Escape', ['ollama'])).toEqual({ kind: 'close' });
    expect(autocompleteKeyAction('Escape', [])).toEqual({ kind: 'close' });
  });

  it('ignores other keys', () => {
    expect(autocompleteKeyAction('ArrowDown', ['ollama'])).toEqual({ kind: 'none' });
    expect(autocompleteKeyAction('Enter', ['ollama'])).toEqual({ kind: 'none' });
  });
});
