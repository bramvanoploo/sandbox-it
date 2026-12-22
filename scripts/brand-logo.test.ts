import { describe, expect, test } from 'bun:test';
import {
  BRAND_THEMES,
  VAULT_GEOMETRY,
  animationStateAtPhase,
  crc32,
  encodeApng,
  encodeGif,
  encodeIcns,
  encodeIco,
  renderAnimatedFrameSvg,
  renderAnimatedSvg,
  renderAppIconSvg,
  renderHorizontalLockupSvg,
  renderMarkSvg,
  renderStackedLockupSvg,
  resolveBrandTheme,
} from './brand-logo';

/** Minimal valid 1×1 RGBA PNG used to test binary container encoders. */
const TINY_PNG = new Uint8Array(
  Buffer.from(
    'iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mP8z8BQDwAEhQGAhKmMIQAAAABJRU5ErkJggg==',
    'base64',
  ),
);

describe('brand-logo theme resolution', () => {
  test('resolves built-in themes and validates custom hex overrides', () => {
    const nord = resolveBrandTheme('dark', {
      name: 'nord',
      primary: '#88c0d0',
      frame: '#eceff4',
      text: '#eceff4',
      bg: '#2e3440',
    });
    expect(nord.name).toBe('nord');
    expect(nord.primary).toBe('#88c0d0');
    expect(nord.tilePrimary).toBe('#88c0d0');
    expect(nord.bg).toBe('#2e3440');

    expect(() => resolveBrandTheme('dark', { primary: 'blue' })).toThrow(/Invalid hex color/);
  });
});

describe('brand-logo SVG generators', () => {
  test('standard mark includes outer hex, depth struts, and 3-face cube', () => {
    const svg = renderMarkSvg(BRAND_THEMES.dark, { size: 64 });
    expect(svg).toContain(VAULT_GEOMETRY.outerHexPoints);
    expect(svg).toContain(VAULT_GEOMETRY.depthStrutsPath);
    expect(svg).toContain(VAULT_GEOMETRY.cubeTopPoints);
    expect(svg).toContain(BRAND_THEMES.dark.primary);
  });

  test('small mark (<=24px) omits depth struts and uses solid inner hex', () => {
    const svg = renderMarkSvg(BRAND_THEMES.dark, { size: 22 });
    expect(svg).not.toContain(VAULT_GEOMETRY.depthStrutsPath);
    expect(svg).toContain(VAULT_GEOMETRY.innerHexPoints);
    expect(svg).not.toContain(VAULT_GEOMETRY.cubeTopPoints);
  });

  test('tray states render distinct markers', () => {
    const idle = renderMarkSvg(BRAND_THEMES['mono-light'], { mono: true, trayState: 'idle' });
    const strict = renderMarkSvg(BRAND_THEMES['mono-light'], { mono: true, trayState: 'strict' });
    const bypassed = renderMarkSvg(BRAND_THEMES['mono-light'], { mono: true, trayState: 'bypassed' });
    expect(idle).not.toContain('#22c55e');
    expect(strict).toContain('#22c55e');
    expect(bypassed).toContain('#ef4444');
    expect(bypassed).toContain('x1="15" y1="15" x2="49" y2="49"');
  });

  test('app icon, lockups, and animated SVGs render valid markup with reduced motion support', () => {
    expect(renderAppIconSvg(BRAND_THEMES.dark, 512)).toContain('linearGradient');
    expect(renderHorizontalLockupSvg(BRAND_THEMES.light)).toContain('Sandbox<tspan');
    expect(renderStackedLockupSvg(BRAND_THEMES.dark)).toContain('Sandbox<tspan');
    const anim = renderAnimatedSvg(BRAND_THEMES.dark, { variant: 'stacked' });
    expect(anim).toContain('@keyframes vault-hex-orbit');
    expect(anim).toContain('prefers-reduced-motion: reduce');
  });
});

describe('animationStateAtPhase', () => {
  test('produces smooth distinct values and loops cleanly at 0 and 1', () => {
    const s0 = animationStateAtPhase(0);
    const s25 = animationStateAtPhase(0.25);
    const s50 = animationStateAtPhase(0.5);
    const s75 = animationStateAtPhase(0.75);
    const s100 = animationStateAtPhase(1);
    expect(s0).toEqual(s100);
    expect(s0.dashOffset).toBe(155);
    expect(s50.dashOffset).toBe(0);
    expect(s25.dashOffset).toBeGreaterThan(0);
    expect(s75.dashOffset).toBe(0);
    expect(s50.translateY).toBeLessThan(s0.translateY);
  });

  test('renderAnimatedFrameSvg embeds deterministic stroke-dashoffset', () => {
    const svg = renderAnimatedFrameSvg(BRAND_THEMES.dark, 0.5, { variant: 'mark', size: 128 });
    expect(svg).toContain('stroke-dashoffset="0"');
  });
});

describe('binary encoders', () => {
  test('encodeIco writes valid header and directory count', () => {
    const ico = encodeIco([
      { size: 16, png: TINY_PNG },
      { size: 256, png: TINY_PNG },
    ]);
    expect(ico[2]).toBe(1); // type ICO
    expect(ico[4]).toBe(2); // 2 images
    expect(ico[6]).toBe(16);
    expect(ico[22]).toBe(0); // 256 encodes as 0
  });

  test('encodeIcns writes icns header and OSType blocks', () => {
    const icns = encodeIcns([
      { size: 32, png: TINY_PNG },
      { size: 256, png: TINY_PNG },
    ]);
    expect(Buffer.from(icns.slice(0, 4)).toString('ascii')).toBe('icns');
    expect(Buffer.from(icns.slice(8, 12)).toString('ascii')).toBe('icp5');
    expect(icns.length).toBe(8 + 2 * (8 + TINY_PNG.length));
  });

  test('encodeApng writes PNG signature, acTL, fcTL, fdAT, and valid CRC32', () => {
    const apng = encodeApng([TINY_PNG, TINY_PNG, TINY_PNG], 100);
    expect(Array.from(apng.slice(0, 8))).toEqual([137, 80, 78, 71, 13, 10, 26, 10]);

    const chunkTypes: string[] = [];
    let pos = 8;
    while (pos + 8 <= apng.length) {
      const len =
        ((apng[pos] << 24) | (apng[pos + 1] << 16) | (apng[pos + 2] << 8) | apng[pos + 3]) >>> 0;
      const type = Buffer.from(apng.slice(pos + 4, pos + 8)).toString('ascii');
      const expectedCrc =
        ((apng[pos + 8 + len] << 24) |
          (apng[pos + 9 + len] << 16) |
          (apng[pos + 10 + len] << 8) |
          apng[pos + 11 + len]) >>>
        0;
      expect(crc32(apng, pos + 4, 4 + len)).toBe(expectedCrc);
      chunkTypes.push(type);
      pos += 12 + len;
    }
    expect(chunkTypes).toContain('acTL');
    expect(chunkTypes.filter((t) => t === 'fcTL')).toHaveLength(3);
    expect(chunkTypes.filter((t) => t === 'IDAT')).toHaveLength(1);
    expect(chunkTypes.filter((t) => t === 'fdAT')).toHaveLength(2);
    expect(chunkTypes.at(-1)).toBe('IEND');
  });

  test('encodeGif writes GIF89a header, NETSCAPE2.0 loop, and trailer', () => {
    const frameA = { width: 2, height: 2, rgba: new Uint8Array(16).fill(0) };
    const frameB = { width: 2, height: 2, rgba: new Uint8Array(16).fill(255) };
    const gif = encodeGif([frameA, frameB], 100);
    expect(Buffer.from(gif.slice(0, 6)).toString('ascii')).toBe('GIF89a');
    expect(Buffer.from(gif).includes(Buffer.from('NETSCAPE2.0', 'ascii'))).toBe(true);
    expect(gif[gif.length - 1]).toBe(0x3b);
  });
});
