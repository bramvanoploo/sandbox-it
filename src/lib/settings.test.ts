import { describe, expect, it } from 'vitest';
import { clampScale } from './settings';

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