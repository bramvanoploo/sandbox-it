import { describe, expect, it } from 'vitest';
import { clampScale, parseScale } from './settings';

describe('clampScale', () => {
  it('clamps below the minimum', () => {
    expect(clampScale(0.5)).toBe(0.8);
  });

  it('clamps above the maximum', () => {
    expect(clampScale(2)).toBe(1.5);
  });

  it('passes in-range values through', () => {
    expect(clampScale(1.1)).toBe(1.1);
  });
});

describe('parseScale', () => {
  it('parses a valid stored value', () => {
    expect(parseScale('1.25')).toBe(1.25);
  });

  it('clamps out-of-range stored values', () => {
    expect(parseScale('2')).toBe(1.5);
  });

  it('rejects non-numeric stored values', () => {
    expect(parseScale('abc')).toBeNull();
  });

  it('rejects missing stored values', () => {
    expect(parseScale(null)).toBeNull();
  });

  it('rejects whitespace-only stored values', () => {
    expect(parseScale('   ')).toBeNull();
  });
});