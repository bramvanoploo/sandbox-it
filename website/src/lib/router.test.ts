import { describe, expect, it } from 'vitest';
import { parseRoute, routePath } from './router.svelte';

describe('router', () => {
  it('parses all supported routes with and without trailing slashes', () => {
    expect(parseRoute('/')).toBe('home');
    expect(parseRoute('')).toBe('home');
    expect(parseRoute('/walkthrough')).toBe('walkthrough');
    expect(parseRoute('/walkthrough/')).toBe('walkthrough');
    expect(parseRoute('/features')).toBe('features');
    expect(parseRoute('/features/')).toBe('features');
    expect(parseRoute('/download')).toBe('download');
    expect(parseRoute('/download/')).toBe('download');
  });

  it('falls back to home on unknown paths', () => {
    expect(parseRoute('/does-not-exist')).toBe('home');
    expect(parseRoute('/docs/something')).toBe('home');
  });

  it('maps RouteId values back to canonical paths', () => {
    expect(routePath('home')).toBe('/');
    expect(routePath('walkthrough')).toBe('/walkthrough');
    expect(routePath('features')).toBe('/features');
    expect(routePath('download')).toBe('/download');
  });
});
