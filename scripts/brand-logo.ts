/**
 * Parametric master library for the Sandbox-It "Isometric Vault" logo.
 * Zero external runtime dependencies — shared source of truth for SVG
 * generation, deterministic animation frames, and binary encoders
 * (ICO, ICNS, APNG, GIF89a).
 */

export type TrayStateName = 'idle' | 'strict' | 'balanced' | 'attention' | 'bypassed';

export interface BrandTheme {
  name: string;
  primary: string;
  frame: string;
  text: string;
  bg: string;
  tileStart: string;
  tileEnd: string;
  tilePrimary: string;
  tileFrame: string;
}

export const BRAND_THEMES: Record<string, BrandTheme> = {
  dark: {
    name: 'dark',
    primary: '#3b82f6',
    frame: '#f4f4f5',
    text: '#f4f4f5',
    bg: '#0b0e12',
    tileStart: '#1a1f2c',
    tileEnd: '#0d1017',
    tilePrimary: '#60a5fa',
    tileFrame: '#f4f4f5',
  },
  light: {
    name: 'light',
    primary: '#2563eb',
    frame: '#18181b',
    text: '#18181b',
    bg: '#f4f4f5',
    tileStart: '#1a1f2c',
    tileEnd: '#0d1017',
    tilePrimary: '#60a5fa',
    tileFrame: '#f4f4f5',
  },
  'mono-light': {
    name: 'mono-light',
    primary: '#ebeef5',
    frame: '#ebeef5',
    text: '#ebeef5',
    bg: '#0b0e12',
    tileStart: '#1a1f2c',
    tileEnd: '#0d1017',
    tilePrimary: '#ebeef5',
    tileFrame: '#ebeef5',
  },
  'mono-dark': {
    name: 'mono-dark',
    primary: '#18181b',
    frame: '#18181b',
    text: '#18181b',
    bg: '#f4f4f5',
    tileStart: '#1a1f2c',
    tileEnd: '#0d1017',
    tilePrimary: '#f4f4f5',
    tileFrame: '#f4f4f5',
  },
};

export const TRAY_DOT_COLORS: Record<Exclude<TrayStateName, 'idle'>, string> = {
  strict: '#22c55e',
  balanced: '#3b82f6',
  attention: '#f59e0b',
  bypassed: '#ef4444',
};

/** Exact 64×64 viewBox geometry for the Isometric Vault mark. */
export const VAULT_GEOMETRY = {
  viewBox: '0 0 64 64',
  outerHexPoints: '32,7 53.65,19.5 53.65,44.5 32,57 10.35,44.5 10.35,19.5',
  outerHexPerimeter: 150,
  innerHexPoints: '32,19.5 42.8,25.75 42.8,38.25 32,44.5 21.2,38.25 21.2,25.75',
  depthStrutsPath: 'M32 7V19.5M53.65 44.5L42.8 38.25M10.35 44.5L21.2 38.25',
  cubeTopPoints: '32,19.5 42.8,25.75 32,32 21.2,25.75',
  cubeLeftPoints: '21.2,25.75 32,32 32,44.5 21.2,38.25',
  cubeRightPoints: '42.8,25.75 32,32 32,44.5 42.8,38.25',
  strokeStandard: 3.9,
  strokeSmall: 4.8,
  strutStrokeWidth: 2.1,
  strutOpacity: 0.28,
} as const;

export const WORDMARK_FONT =
  "system-ui, -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, sans-serif";

const HEX_COLOR_RE = /^#[0-9a-f]{6}$/i;

export function assertHexColor(value: string, label: string): string {
  const trimmed = value.trim();
  if (!HEX_COLOR_RE.test(trimmed)) {
    throw new Error(`Invalid hex color for ${label}: "${value}" (expected #rrggbb)`);
  }
  return trimmed.toLowerCase();
}

export function resolveBrandTheme(
  baseNameOrTheme: string | BrandTheme,
  overrides: Partial<Omit<BrandTheme, 'name'>> & { name?: string } = {},
): BrandTheme {
  const base =
    typeof baseNameOrTheme === 'string'
      ? (BRAND_THEMES[baseNameOrTheme] ?? BRAND_THEMES.dark)
      : baseNameOrTheme;

  return {
    name: overrides.name ?? (typeof baseNameOrTheme === 'string' ? baseNameOrTheme : base.name),
    primary: overrides.primary ? assertHexColor(overrides.primary, 'primary') : base.primary,
    frame: overrides.frame ? assertHexColor(overrides.frame, 'frame') : base.frame,
    text: overrides.text ? assertHexColor(overrides.text, 'text') : base.text,
    bg: overrides.bg ? assertHexColor(overrides.bg, 'bg') : base.bg,
    tileStart: overrides.tileStart
      ? assertHexColor(overrides.tileStart, 'tileStart')
      : base.tileStart,
    tileEnd: overrides.tileEnd ? assertHexColor(overrides.tileEnd, 'tileEnd') : base.tileEnd,
    tilePrimary: overrides.tilePrimary
      ? assertHexColor(overrides.tilePrimary, 'tilePrimary')
      : overrides.primary
        ? assertHexColor(overrides.primary, 'primary')
        : base.tilePrimary,
    tileFrame: overrides.tileFrame
      ? assertHexColor(overrides.tileFrame, 'tileFrame')
      : base.tileFrame,
  };
}

function renderInnerVaultMarkup(
  primary: string,
  frameColor: string,
  opts: { small: boolean; trayState?: TrayStateName; cubeTransform?: string },
): string {
  const { small, trayState, cubeTransform } = opts;
  const sw = small ? VAULT_GEOMETRY.strokeSmall : VAULT_GEOMETRY.strokeStandard;
  const isIdle = trayState === 'idle';
  const isBypassed = trayState === 'bypassed';

  const struts =
    !small && !isIdle && !isBypassed
      ? `<path d="${VAULT_GEOMETRY.depthStrutsPath}" stroke="${frameColor}" stroke-opacity="${VAULT_GEOMETRY.strutOpacity}" stroke-width="${VAULT_GEOMETRY.strutStrokeWidth}" stroke-linecap="round"/>`
      : '';

  let inner: string;
  if (isIdle) {
    inner = `<polygon points="${VAULT_GEOMETRY.innerHexPoints}" stroke="${primary}" stroke-width="${(sw * 0.85).toFixed(2)}" stroke-linejoin="round" stroke-opacity="0.72"/>`;
  } else if (isBypassed) {
    inner = `<line x1="15" y1="15" x2="49" y2="49" stroke="${primary}" stroke-width="${sw}" stroke-linecap="round"/>`;
  } else if (small) {
    inner = `<polygon points="${VAULT_GEOMETRY.innerHexPoints}" fill="${primary}"/>`;
  } else {
    const gOpen = cubeTransform ? `<g transform="${cubeTransform}">` : '<g>';
    inner = `${gOpen}<polygon points="${VAULT_GEOMETRY.cubeTopPoints}" fill="${primary}" fill-opacity="0.9"/><polygon points="${VAULT_GEOMETRY.cubeLeftPoints}" fill="${primary}" fill-opacity="0.6"/><polygon points="${VAULT_GEOMETRY.cubeRightPoints}" fill="${primary}"/></g>`;
  }

  return `${struts}${inner}`;
}

export interface RenderMarkOptions {
  size?: number;
  mono?: boolean;
  trayState?: TrayStateName;
  dotBg?: string;
}

export function renderMarkSvg(theme: BrandTheme, opts: RenderMarkOptions = {}): string {
  const size = opts.size ?? 64;
  const mono = opts.mono ?? false;
  const small = size <= 24 || Boolean(opts.trayState);
  const sw = small ? VAULT_GEOMETRY.strokeSmall : VAULT_GEOMETRY.strokeStandard;
  const primary = mono ? theme.frame : theme.primary;
  const frameColor = theme.frame;

  const dot =
    opts.trayState && opts.trayState !== 'idle'
      ? `<circle cx="51" cy="51" r="9.5" fill="${opts.dotBg ?? theme.bg}"/><circle cx="51" cy="51" r="7" fill="${TRAY_DOT_COLORS[opts.trayState]}"/>`
      : '';

  return `<svg width="${size}" height="${size}" viewBox="${VAULT_GEOMETRY.viewBox}" fill="none" xmlns="http://www.w3.org/2000/svg">
  <polygon points="${VAULT_GEOMETRY.outerHexPoints}" stroke="${frameColor}" stroke-width="${sw}" stroke-linejoin="round"/>
  ${renderInnerVaultMarkup(primary, frameColor, { small, trayState: opts.trayState })}
  ${dot}
</svg>`;
}

export function renderAppIconSvg(theme: BrandTheme, size = 1024): string {
  const gradId = 'vault-tile-bg';
  return `<svg width="${size}" height="${size}" viewBox="0 0 64 64" fill="none" xmlns="http://www.w3.org/2000/svg">
  <defs>
    <linearGradient id="${gradId}" x1="12" y1="4" x2="52" y2="60" gradientUnits="userSpaceOnUse">
      <stop offset="0" stop-color="${theme.tileStart}"/>
      <stop offset="1" stop-color="${theme.tileEnd}"/>
    </linearGradient>
  </defs>
  <rect x="2" y="2" width="60" height="60" rx="14" fill="url(#${gradId})" stroke="rgba(255,255,255,0.1)" stroke-width="1"/>
  <g transform="translate(8,8) scale(0.75)">
    <polygon points="${VAULT_GEOMETRY.outerHexPoints}" stroke="${theme.tileFrame}" stroke-width="4.2" stroke-linejoin="round"/>
    ${renderInnerVaultMarkup(theme.tilePrimary, theme.tileFrame, { small: false })}
  </g>
</svg>`;
}

export function renderHorizontalLockupSvg(
  theme: BrandTheme,
  opts: { width?: number; mono?: boolean } = {},
): string {
  const width = opts.width ?? 240;
  const height = Math.round((width * 64) / 240);
  const mono = opts.mono ?? false;
  const primary = mono ? theme.frame : theme.primary;
  const textColor = mono ? theme.frame : theme.text;
  const dashColor = mono ? theme.frame : theme.primary;

  return `<svg width="${width}" height="${height}" viewBox="0 0 240 64" fill="none" xmlns="http://www.w3.org/2000/svg">
  <g transform="translate(6,6) scale(0.8125)">
    <polygon points="${VAULT_GEOMETRY.outerHexPoints}" stroke="${theme.frame}" stroke-width="${VAULT_GEOMETRY.strokeStandard}" stroke-linejoin="round"/>
    ${renderInnerVaultMarkup(primary, theme.frame, { small: false })}
  </g>
  <text x="68" y="42" fill="${textColor}" font-family="${WORDMARK_FONT}" font-size="30" font-weight="600" letter-spacing="-0.02em">Sandbox<tspan fill="${dashColor}">-</tspan>It</text>
</svg>`;
}

export function renderStackedLockupSvg(
  theme: BrandTheme,
  opts: { width?: number; mono?: boolean } = {},
): string {
  const width = opts.width ?? 220;
  const height = Math.round((width * 160) / 220);
  const mono = opts.mono ?? false;
  const primary = mono ? theme.frame : theme.primary;
  const textColor = mono ? theme.frame : theme.text;
  const dashColor = mono ? theme.frame : theme.primary;

  return `<svg width="${width}" height="${height}" viewBox="0 0 220 160" fill="none" xmlns="http://www.w3.org/2000/svg">
  <g transform="translate(62,12) scale(1.5)">
    <polygon points="${VAULT_GEOMETRY.outerHexPoints}" stroke="${theme.frame}" stroke-width="${VAULT_GEOMETRY.strokeStandard}" stroke-linejoin="round"/>
    ${renderInnerVaultMarkup(primary, theme.frame, { small: false })}
  </g>
  <text x="110" y="138" text-anchor="middle" fill="${textColor}" font-family="${WORDMARK_FONT}" font-size="28" font-weight="600" letter-spacing="-0.02em">Sandbox<tspan fill="${dashColor}">-</tspan>It</text>
</svg>`;
}

export interface AnimatedSvgOptions {
  variant: 'mark' | 'stacked';
  durationSec?: number;
  background?: string;
}

export function renderAnimatedSvg(theme: BrandTheme, opts: AnimatedSvgOptions): string {
  const duration = opts.durationSec ?? 2.8;
  const bgRect = opts.background
    ? `<rect width="${opts.variant === 'mark' ? 64 : 220}" height="${opts.variant === 'mark' ? 64 : 160}" fill="${opts.background}"/>`
    : '';
  const viewBox = opts.variant === 'mark' ? '0 0 64 64' : '0 0 220 160';
  const width = opts.variant === 'mark' ? 256 : 320;
  const height = opts.variant === 'mark' ? 256 : Math.round((320 * 160) / 220);

  const vaultGroup = `
    <polygon points="${VAULT_GEOMETRY.outerHexPoints}" stroke="${theme.frame}" stroke-opacity="0.2" stroke-width="${VAULT_GEOMETRY.strokeStandard}" stroke-linejoin="round"/>
    <polygon class="vault-hex-trace" points="${VAULT_GEOMETRY.outerHexPoints}" stroke="${theme.frame}" stroke-width="${VAULT_GEOMETRY.strokeStandard}" stroke-linejoin="round" stroke-linecap="round"/>
    <path d="${VAULT_GEOMETRY.depthStrutsPath}" stroke="${theme.frame}" stroke-opacity="${VAULT_GEOMETRY.strutOpacity}" stroke-width="${VAULT_GEOMETRY.strutStrokeWidth}" stroke-linecap="round"/>
    <g class="vault-cube-float">
      <polygon points="${VAULT_GEOMETRY.cubeTopPoints}" fill="${theme.primary}" fill-opacity="0.9"/>
      <polygon points="${VAULT_GEOMETRY.cubeLeftPoints}" fill="${theme.primary}" fill-opacity="0.6"/>
      <polygon points="${VAULT_GEOMETRY.cubeRightPoints}" fill="${theme.primary}"/>
    </g>`;

  const content =
    opts.variant === 'mark'
      ? vaultGroup
      : `<g transform="translate(62,12) scale(1.5)">${vaultGroup}</g>
  <text x="110" y="138" text-anchor="middle" fill="${theme.text}" font-family="${WORDMARK_FONT}" font-size="28" font-weight="600" letter-spacing="-0.02em">Sandbox<tspan fill="${theme.primary}">-</tspan>It</text>`;

  return `<svg width="${width}" height="${height}" viewBox="${viewBox}" fill="none" xmlns="http://www.w3.org/2000/svg">
  <style>
    @keyframes vault-hex-orbit {
      0% { stroke-dashoffset: 155; }
      48% { stroke-dashoffset: 0; }
      84% { stroke-dashoffset: 0; }
      100% { stroke-dashoffset: -155; }
    }
    @keyframes vault-cube-float {
      0%, 100% { transform: translateY(1.2px) scale(0.98); }
      50% { transform: translateY(-2.4px) scale(1.02); }
    }
    .vault-hex-trace {
      stroke-dasharray: 155;
      animation: vault-hex-orbit ${duration}s cubic-bezier(0.45, 0, 0.2, 1) infinite;
    }
    .vault-cube-float {
      transform-origin: 32px 32px;
      animation: vault-cube-float ${duration}s ease-in-out infinite;
    }
    @media (prefers-reduced-motion: reduce) {
      .vault-hex-trace { animation: none; stroke-dashoffset: 0; }
      .vault-cube-float { animation: none; transform: none; }
    }
  </style>
  ${bgRect}
  ${content}
</svg>`;
}

function easeInOutQuad(t: number): number {
  return t < 0.5 ? 2 * t * t : 1 - Math.pow(-2 * t + 2, 2) / 2;
}

export interface AnimationFrameState {
  dashOffset: number;
  translateY: number;
  scale: number;
}

/** Deterministic animation math for normalized phase in [0, 1). Loops cleanly at 0 == 1. */
export function animationStateAtPhase(phase: number): AnimationFrameState {
  const p = ((phase % 1) + 1) % 1;
  let dashOffset = 0;
  if (p < 0.48) {
    dashOffset = 155 * (1 - easeInOutQuad(p / 0.48));
  } else if (p < 0.84) {
    dashOffset = 0;
  } else {
    dashOffset = -155 * easeInOutQuad((p - 0.84) / 0.16);
  }

  const wave = 0.5 - 0.5 * Math.cos(p * Math.PI * 2);
  const translateY = 1.2 + (-2.4 - 1.2) * wave;
  const scale = 0.98 + (1.02 - 0.98) * wave;

  return {
    dashOffset: Number(dashOffset.toFixed(3)),
    translateY: Number(translateY.toFixed(3)),
    scale: Number(scale.toFixed(4)),
  };
}

export function renderAnimatedFrameSvg(
  theme: BrandTheme,
  phase: number,
  opts: { variant: 'mark' | 'stacked'; size?: number; background?: string },
): string {
  const state = animationStateAtPhase(phase);
  const viewBox = opts.variant === 'mark' ? '0 0 64 64' : '0 0 220 160';
  const width = opts.size ?? (opts.variant === 'mark' ? 256 : 320);
  const height =
    opts.variant === 'mark' ? width : Math.round((width * 160) / 220);
  const bgRect = opts.background
    ? `<rect width="${opts.variant === 'mark' ? 64 : 220}" height="${opts.variant === 'mark' ? 64 : 160}" fill="${opts.background}"/>`
    : '';
  const cubeTransform = `translate(0 ${state.translateY}) translate(32 32) scale(${state.scale}) translate(-32 -32)`;

  const vaultGroup = `
    <polygon points="${VAULT_GEOMETRY.outerHexPoints}" stroke="${theme.frame}" stroke-opacity="0.2" stroke-width="${VAULT_GEOMETRY.strokeStandard}" stroke-linejoin="round"/>
    <polygon points="${VAULT_GEOMETRY.outerHexPoints}" stroke="${theme.frame}" stroke-width="${VAULT_GEOMETRY.strokeStandard}" stroke-linejoin="round" stroke-linecap="round" stroke-dasharray="155" stroke-dashoffset="${state.dashOffset}"/>
    ${renderInnerVaultMarkup(theme.primary, theme.frame, { small: false, cubeTransform })}`;

  const content =
    opts.variant === 'mark'
      ? vaultGroup
      : `<g transform="translate(62,12) scale(1.5)">${vaultGroup}</g>
  <text x="110" y="138" text-anchor="middle" fill="${theme.text}" font-family="${WORDMARK_FONT}" font-size="28" font-weight="600" letter-spacing="-0.02em">Sandbox<tspan fill="${theme.primary}">-</tspan>It</text>`;

  return `<svg width="${width}" height="${height}" viewBox="${viewBox}" fill="none" xmlns="http://www.w3.org/2000/svg">
  ${bgRect}
  ${content}
</svg>`;
}

// =============================================================================
// Pure-TypeScript Binary Format Encoders (ICO, ICNS, APNG, GIF89a)
// =============================================================================

const CRC32_TABLE = (() => {
  const table = new Uint32Array(256);
  for (let i = 0; i < 256; i++) {
    let c = i;
    for (let j = 0; j < 8; j++) {
      c = c & 1 ? 0xedb88320 ^ (c >>> 1) : c >>> 1;
    }
    table[i] = c >>> 0;
  }
  return table;
})();

export function crc32(bytes: Uint8Array, offset = 0, length = bytes.length - offset): number {
  let c = 0xffffffff;
  for (let i = offset; i < offset + length; i++) {
    c = CRC32_TABLE[(c ^ bytes[i]) & 0xff] ^ (c >>> 8);
  }
  return (c ^ 0xffffffff) >>> 0;
}

function writeU32BE(buf: Uint8Array, offset: number, val: number): void {
  buf[offset] = (val >>> 24) & 0xff;
  buf[offset + 1] = (val >>> 16) & 0xff;
  buf[offset + 2] = (val >>> 8) & 0xff;
  buf[offset + 3] = val & 0xff;
}

function writeU16BE(buf: Uint8Array, offset: number, val: number): void {
  buf[offset] = (val >>> 8) & 0xff;
  buf[offset + 1] = val & 0xff;
}

function writeU16LE(buf: Uint8Array, offset: number, val: number): void {
  buf[offset] = val & 0xff;
  buf[offset + 1] = (val >>> 8) & 0xff;
}

function writeU32LE(buf: Uint8Array, offset: number, val: number): void {
  buf[offset] = val & 0xff;
  buf[offset + 1] = (val >>> 8) & 0xff;
  buf[offset + 2] = (val >>> 16) & 0xff;
  buf[offset + 3] = (val >>> 24) & 0xff;
}

function concatBytes(chunks: Uint8Array[]): Uint8Array {
  let total = 0;
  for (const c of chunks) total += c.length;
  const out = new Uint8Array(total);
  let pos = 0;
  for (const c of chunks) {
    out.set(c, pos);
    pos += c.length;
  }
  return out;
}

/** Encode PNG-compressed entries into a Windows/browser .ico container. */
export function encodeIco(entries: Array<{ size: number; png: Uint8Array }>): Uint8Array {
  const headerSize = 6;
  const dirSize = 16 * entries.length;
  let dataOffset = headerSize + dirSize;
  const header = new Uint8Array(headerSize + dirSize);
  writeU16LE(header, 0, 0); // reserved
  writeU16LE(header, 2, 1); // type: ICO
  writeU16LE(header, 4, entries.length);

  for (let i = 0; i < entries.length; i++) {
    const e = entries[i];
    const base = headerSize + i * 16;
    header[base] = e.size >= 256 ? 0 : e.size;
    header[base + 1] = e.size >= 256 ? 0 : e.size;
    header[base + 2] = 0; // palette count
    header[base + 3] = 0; // reserved
    writeU16LE(header, base + 4, 1); // color planes
    writeU16LE(header, base + 6, 32); // bits per pixel
    writeU32LE(header, base + 8, e.png.length);
    writeU32LE(header, base + 12, dataOffset);
    dataOffset += e.png.length;
  }

  return concatBytes([header, ...entries.map((e) => e.png)]);
}

const ICNS_OSTYPE: Record<number, string> = {
  16: 'icp4',
  32: 'icp5',
  64: 'icp6',
  128: 'ic07',
  256: 'ic08',
  512: 'ic09',
  1024: 'ic10',
};

/** Encode PNG entries into a macOS .icns container. */
export function encodeIcns(
  entries: Array<{ size: 16 | 32 | 64 | 128 | 256 | 512 | 1024; png: Uint8Array }>,
): Uint8Array {
  const blocks: Uint8Array[] = [];
  for (const e of entries) {
    const ostype = ICNS_OSTYPE[e.size];
    if (!ostype) continue;
    const block = new Uint8Array(8 + e.png.length);
    for (let i = 0; i < 4; i++) block[i] = ostype.charCodeAt(i);
    writeU32BE(block, 4, block.length);
    block.set(e.png, 8);
    blocks.push(block);
  }
  const bodySize = blocks.reduce((acc, b) => acc + b.length, 0);
  const header = new Uint8Array(8);
  header[0] = 0x69; // i
  header[1] = 0x63; // c
  header[2] = 0x6e; // n
  header[3] = 0x73; // s
  writeU32BE(header, 4, 8 + bodySize);
  return concatBytes([header, ...blocks]);
}

const PNG_SIG = new Uint8Array([137, 80, 78, 71, 13, 10, 26, 10]);

interface PngChunk {
  type: string;
  data: Uint8Array;
}

function parsePngChunks(png: Uint8Array): PngChunk[] {
  for (let i = 0; i < PNG_SIG.length; i++) {
    if (png[i] !== PNG_SIG[i]) throw new Error('Invalid PNG signature');
  }
  const chunks: PngChunk[] = [];
  let pos = 8;
  while (pos + 8 <= png.length) {
    const len =
      ((png[pos] << 24) | (png[pos + 1] << 16) | (png[pos + 2] << 8) | png[pos + 3]) >>> 0;
    const type = String.fromCharCode(
      png[pos + 4],
      png[pos + 5],
      png[pos + 6],
      png[pos + 7],
    );
    const data = png.slice(pos + 8, pos + 8 + len);
    chunks.push({ type, data });
    pos += 12 + len;
    if (type === 'IEND') break;
  }
  return chunks;
}

function makePngChunk(type: string, data: Uint8Array): Uint8Array {
  const out = new Uint8Array(12 + data.length);
  writeU32BE(out, 0, data.length);
  for (let i = 0; i < 4; i++) out[4 + i] = type.charCodeAt(i);
  out.set(data, 8);
  const crc = crc32(out, 4, 4 + data.length);
  writeU32BE(out, 8 + data.length, crc);
  return out;
}

/** Encode equal-sized PNG frames into an infinitely looping APNG. */
export function encodeApng(pngFrames: Uint8Array[], delayMs: number): Uint8Array {
  if (pngFrames.length === 0) throw new Error('APNG requires at least one frame');
  const firstChunks = parsePngChunks(pngFrames[0]);
  const ihdr = firstChunks.find((c) => c.type === 'IHDR');
  if (!ihdr) throw new Error('PNG missing IHDR chunk');
  const width =
    ((ihdr.data[0] << 24) | (ihdr.data[1] << 16) | (ihdr.data[2] << 8) | ihdr.data[3]) >>> 0;
  const height =
    ((ihdr.data[4] << 24) | (ihdr.data[5] << 16) | (ihdr.data[6] << 8) | ihdr.data[7]) >>> 0;

  const out: Uint8Array[] = [PNG_SIG, makePngChunk('IHDR', ihdr.data)];

  const actl = new Uint8Array(8);
  writeU32BE(actl, 0, pngFrames.length);
  writeU32BE(actl, 4, 0); // infinite loop
  out.push(makePngChunk('acTL', actl));

  let seq = 0;
  const makeFctl = () => {
    const fctl = new Uint8Array(26);
    writeU32BE(fctl, 0, seq++);
    writeU32BE(fctl, 4, width);
    writeU32BE(fctl, 8, height);
    writeU32BE(fctl, 12, 0); // x_offset
    writeU32BE(fctl, 16, 0); // y_offset
    writeU16BE(fctl, 20, Math.max(1, Math.round(delayMs)));
    writeU16BE(fctl, 22, 1000); // denominator (ms)
    fctl[24] = 1; // dispose_op: background
    fctl[25] = 0; // blend_op: source
    return makePngChunk('fcTL', fctl);
  };

  for (let i = 0; i < pngFrames.length; i++) {
    const chunks = i === 0 ? firstChunks : parsePngChunks(pngFrames[i]);
    const idatParts = chunks.filter((c) => c.type === 'IDAT').map((c) => c.data);
    if (idatParts.length === 0) throw new Error(`Frame ${i} missing IDAT chunk`);
    const idat = concatBytes(idatParts);
    out.push(makeFctl());
    if (i === 0) {
      out.push(makePngChunk('IDAT', idat));
    } else {
      const fdat = new Uint8Array(4 + idat.length);
      writeU32BE(fdat, 0, seq++);
      fdat.set(idat, 4);
      out.push(makePngChunk('fdAT', fdat));
    }
  }

  out.push(makePngChunk('IEND', new Uint8Array(0)));
  return concatBytes(out);
}

/** Build a 256-color palette from a 6×6×6 RGB cube + top exact colors in frame 0. */
function buildGifPalette(rgba: Uint8Array): Uint8Array {
  const palette = new Uint8Array(256 * 3);
  let idx = 0;
  for (let r = 0; r < 6; r++) {
    for (let g = 0; g < 6; g++) {
      for (let b = 0; b < 6; b++) {
        palette[idx++] = Math.round((r * 255) / 5);
        palette[idx++] = Math.round((g * 255) / 5);
        palette[idx++] = Math.round((b * 255) / 5);
      }
    }
  }
  // Remaining 40 slots: most frequent exact colors (gives crisp UI/brand shades)
  const counts = new Map<number, number>();
  for (let i = 0; i + 3 < rgba.length; i += 4) {
    const key = (rgba[i] << 16) | (rgba[i + 1] << 8) | rgba[i + 2];
    counts.set(key, (counts.get(key) ?? 0) + 1);
  }
  const top = [...counts.entries()].sort((a, b) => b[1] - a[1]).slice(0, 40);
  for (const [key] of top) {
    palette[idx++] = (key >>> 16) & 0xff;
    palette[idx++] = (key >>> 8) & 0xff;
    palette[idx++] = key & 0xff;
  }
  return palette;
}

function lzwEncode(indices: Uint8Array, minCodeSize = 8): Uint8Array {
  const clearCode = 1 << minCodeSize;
  const endCode = clearCode + 1;
  let codeSize = minCodeSize + 1;
  let nextCode = endCode + 1;
  const maxCode = 4096;

  const bytes: number[] = [];
  let bitBuf = 0;
  let bitCount = 0;
  const emit = (code: number) => {
    bitBuf |= code << bitCount;
    bitCount += codeSize;
    while (bitCount >= 8) {
      bytes.push(bitBuf & 0xff);
      bitBuf >>>= 8;
      bitCount -= 8;
    }
  };

  let dict = new Map<number, number>();
  const resetDict = () => {
    dict = new Map<number, number>();
    codeSize = minCodeSize + 1;
    nextCode = endCode + 1;
  };

  emit(clearCode);
  let prefix = indices[0];
  for (let i = 1; i < indices.length; i++) {
    const k = indices[i];
    const key = (prefix << 8) | k;
    const hit = dict.get(key);
    if (hit !== undefined) {
      prefix = hit;
    } else {
      emit(prefix);
      if (nextCode < maxCode) {
        dict.set(key, nextCode++);
        if (nextCode > 1 << codeSize && codeSize < 12) codeSize++;
      } else {
        emit(clearCode);
        resetDict();
      }
      prefix = k;
    }
  }
  emit(prefix);
  emit(endCode);
  if (bitCount > 0) bytes.push(bitBuf & 0xff);

  // Split into GIF sub-blocks (max 255 bytes each)
  const out: number[] = [minCodeSize];
  for (let i = 0; i < bytes.length; i += 255) {
    const chunk = bytes.slice(i, i + 255);
    out.push(chunk.length, ...chunk);
  }
  out.push(0); // block terminator
  return new Uint8Array(out);
}

/** Encode equal-sized opaque RGBA frames into an infinitely looping GIF89a. */
export function encodeGif(
  frames: Array<{ width: number; height: number; rgba: Uint8Array }>,
  delayMs: number,
): Uint8Array {
  if (frames.length === 0) throw new Error('GIF requires at least one frame');
  const { width, height } = frames[0];
  const palette = buildGifPalette(frames[0].rgba);
  const nearestCache = new Map<number, number>();
  const nearestColor = (r: number, g: number, b: number): number => {
    const key = (r << 16) | (g << 8) | b;
    const cached = nearestCache.get(key);
    if (cached !== undefined) return cached;
    let bestIdx = 0;
    let bestDist = Infinity;
    for (let i = 0; i < 256; i++) {
      const dr = r - palette[i * 3];
      const dg = g - palette[i * 3 + 1];
      const db = b - palette[i * 3 + 2];
      const dist = dr * dr + dg * dg + db * db;
      if (dist < bestDist) {
        bestDist = dist;
        bestIdx = i;
        if (dist === 0) break;
      }
    }
    nearestCache.set(key, bestIdx);
    return bestIdx;
  };

  const parts: Uint8Array[] = [];
  // Header + Logical Screen Descriptor (256-color global color table)
  const header = new Uint8Array(13);
  const sig = 'GIF89a';
  for (let i = 0; i < 6; i++) header[i] = sig.charCodeAt(i);
  writeU16LE(header, 6, width);
  writeU16LE(header, 8, height);
  header[10] = 0xf7; // global color table flag + 8-bit resolution + 256 colors
  header[11] = 0; // background color index
  header[12] = 0; // pixel aspect ratio
  parts.push(header, palette);

  // NETSCAPE2.0 looping extension (infinite)
  parts.push(
    new Uint8Array([
      0x21, 0xff, 0x0b, 0x4e, 0x45, 0x54, 0x53, 0x43, 0x41, 0x50, 0x45, 0x32, 0x2e, 0x30, 0x03,
      0x01, 0x00, 0x00, 0x00,
    ]),
  );

  const delayCs = Math.max(2, Math.round(delayMs / 10));
  for (const frame of frames) {
    // Graphic Control Extension
    const gce = new Uint8Array(8);
    gce[0] = 0x21;
    gce[1] = 0xf9;
    gce[2] = 4;
    gce[3] = 0; // disposal: none (opaque frames overwrite cleanly)
    writeU16LE(gce, 4, delayCs);
    gce[6] = 0; // transparent index (unused)
    gce[7] = 0;
    parts.push(gce);

    // Image Descriptor
    const desc = new Uint8Array(10);
    desc[0] = 0x2c;
    writeU16LE(desc, 1, 0);
    writeU16LE(desc, 3, 0);
    writeU16LE(desc, 5, width);
    writeU16LE(desc, 7, height);
    desc[9] = 0;
    parts.push(desc);

    // Quantize pixels
    const pixelCount = width * height;
    const indices = new Uint8Array(pixelCount);
    for (let i = 0; i < pixelCount; i++) {
      const o = i * 4;
      indices[i] = nearestColor(frame.rgba[o], frame.rgba[o + 1], frame.rgba[o + 2]);
    }
    parts.push(lzwEncode(indices, 8));
  }

  parts.push(new Uint8Array([0x3b])); // trailer
  return concatBytes(parts);
}
