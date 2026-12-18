import { describe, expect, it } from 'vitest';
import { entryPath, parsePortList } from './utils';

describe('entryPath', () => {
  it('returns the path for plain and literal entries', () => {
    expect(entryPath('~/Downloads')).toBe('~/Downloads');
    expect(entryPath({ path: '~/.ssh', literal: true })).toBe('~/.ssh');
  });
});

describe('parsePortList', () => {
  it('parses comma-separated ports', () => {
    expect(parsePortList('80, 443')).toEqual([80, 443]);
  });

  it('treats empty input as an empty list', () => {
    expect(parsePortList('')).toEqual([]);
  });

  it.each(['80,abc', '0', '70000', '1.5', '80,,443'])('rejects %s', (input) => {
    expect(parsePortList(input)).toBeNull();
  });
});