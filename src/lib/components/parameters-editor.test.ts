import { describe, expect, it } from 'vitest';
import {
  addParameterRow,
  removeParameterRow,
  updateParameterRow,
} from './parameters-editor';
import type { CommandParameter } from '$lib/types/profile';

const rows: CommandParameter[] = [
  { flag: '--verbose', value: null },
  { flag: '--port', value: '8080' },
];

describe('parameters-editor helpers', () => {
  it('updateParameterRow patches only the row at the index', () => {
    const next = updateParameterRow(rows, 1, { value: '9090' });
    expect(next).toEqual([
      { flag: '--verbose', value: null },
      { flag: '--port', value: '9090' },
    ]);
    expect(next).not.toBe(rows);
    expect(rows[1].value).toBe('8080');
  });

  it('addParameterRow appends an empty row', () => {
    const next = addParameterRow(rows);
    expect(next).toEqual([...rows, { flag: '', value: null }]);
    expect(rows).toHaveLength(2);
  });

  it('removeParameterRow filters out the row at the index', () => {
    const next = removeParameterRow(rows, 0);
    expect(next).toEqual([{ flag: '--port', value: '8080' }]);
    expect(rows).toHaveLength(2);
  });
});
