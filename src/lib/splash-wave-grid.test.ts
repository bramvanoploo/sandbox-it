import { readFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { describe, expect, it } from 'vitest';

type Rgb = [number, number, number];
interface WaveGridApi {
  DEFAULTS: {
    tiltDeg: number;
    fog: number;
    angleDeg: number;
    density: number;
    frequency: number;
    maxAlphaDark: number;
    maxAlphaLight: number;
    maxFps: number;
    maxDpr: number;
    idleTimeoutMs: number;
  };
  parseCssColor: (raw: string, fallback: Rgb) => Rgb;
  blendRgb: (a: Rgb, b: Rgb, t: number) => Rgb;
  projectPoint: (
    wx: number,
    wy: number,
    wz: number,
    width: number,
    height: number,
    opts?: { tiltDeg?: number; fog?: number; camDist?: number; focalScale?: number },
  ) => { x: number; y: number; depth: number; focal: number } | null;
  rayPlaneHit: (
    nx: number,
    ny: number,
    width: number,
    height: number,
    opts?: { tiltDeg?: number; fog?: number; camDist?: number; focalScale?: number },
  ) => { x: number; z: number } | null;
}

function loadWaveGridApi(): WaveGridApi {
  const source = readFileSync(resolve('public/splash-wave-grid.js'), 'utf8');
  const fn = new Function(source);
  fn();
  return (globalThis as unknown as { __SANDBOX_IT_WAVE_GRID__: WaveGridApi })
    .__SANDBOX_IT_WAVE_GRID__;
}

const api = loadWaveGridApi();

describe('splash-wave-grid helpers', () => {
  it('uses tilt 50, fog 0.2, angle 0, density 1, frequency 1 defaults', () => {
    expect(api.DEFAULTS.tiltDeg).toBe(50);
    expect(api.DEFAULTS.fog).toBe(0.2);
    expect(api.DEFAULTS.angleDeg).toBe(0);
    expect(api.DEFAULTS.density).toBe(1);
    expect(api.DEFAULTS.frequency).toBe(1);
  });

  it('uses lightweight 20 fps, dpr 1, and 10 s idle timeout defaults', () => {
    expect(api.DEFAULTS.maxFps).toBe(20);
    expect(api.DEFAULTS.maxDpr).toBe(1);
    expect(api.DEFAULTS.idleTimeoutMs).toBe(10000);
  });

  it('parses hex, rgb, rgba, and falls back on invalid colors', () => {
    const fb: Rgb = [10, 20, 30];
    expect(api.parseCssColor('#3b82f6', fb)).toEqual([59, 130, 246]);
    expect(api.parseCssColor('#fff', fb)).toEqual([255, 255, 255]);
    expect(api.parseCssColor('rgb(24, 24, 27)', fb)).toEqual([24, 24, 27]);
    expect(api.parseCssColor('rgba(136, 192, 208, 0.5)', fb)).toEqual([136, 192, 208]);
    expect(api.parseCssColor('not-a-color', fb)).toEqual(fb);
    expect(api.parseCssColor('', fb)).toEqual(fb);
  });

  it('blends RGB colors cleanly at endpoints and midpoint', () => {
    expect(api.blendRgb([0, 0, 0], [100, 200, 50], 0)).toEqual([0, 0, 0]);
    expect(api.blendRgb([0, 0, 0], [100, 200, 50], 0.5)).toEqual([50, 100, 25]);
    expect(api.blendRgb([0, 0, 0], [100, 200, 50], 1)).toEqual([100, 200, 50]);
    expect(api.blendRgb([0, 0, 0], [100, 200, 50], 2)).toEqual([100, 200, 50]);
  });

  it('projects grid center to viewport center and shrinks farther points', () => {
    const w = 1280;
    const h = 720;
    const center = api.projectPoint(0, 0, 0, w, h);
    expect(center).not.toBeNull();
    expect(center!.x).toBeCloseTo(w / 2, 3);
    expect(center!.y).toBeCloseTo(h / 2, 3);

    const near = api.projectPoint(0, 0, -5, w, h);
    const far = api.projectPoint(0, 0, 12, w, h);
    expect(near).not.toBeNull();
    expect(far).not.toBeNull();
    expect(far!.depth).toBeGreaterThan(near!.depth);

    const behind = api.projectPoint(0, 0, -50, w, h);
    expect(behind).toBeNull();
  });

  it('rayPlaneHit maps viewport center (0.5, 0.5) onto world origin (0, 0)', () => {
    const hit = api.rayPlaneHit(0.5, 0.5, 1280, 720);
    expect(hit).not.toBeNull();
    expect(hit!.x).toBeCloseTo(0, 3);
    expect(hit!.z).toBeCloseTo(0, 3);
  });
});
