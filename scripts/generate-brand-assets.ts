import { mkdirSync, writeFileSync } from 'node:fs';
import { join, resolve } from 'node:path';
import { chromium, type Page } from '@playwright/test';
import {
  BRAND_THEMES,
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
  type BrandTheme,
  type TrayStateName,
} from './brand-logo';

interface CliOptions {
  themeName?: string;
  overrides: Partial<Omit<BrandTheme, 'name'>>;
  outDir: string;
  formats: Set<string>;
  frames: number;
  durationMs: number;
  syncAppIcons: boolean;
}

function parseArgs(argv: string[]): CliOptions {
  const opts: CliOptions = {
    overrides: {},
    outDir: 'assets/brand',
    formats: new Set(['svg', 'png', 'webp', 'ico', 'icns', 'apng', 'gif']),
    frames: 28,
    durationMs: 2800,
    syncAppIcons: false,
  };

  for (let i = 0; i < argv.length; i++) {
    const arg = argv[i];
    const next = () => {
      const val = argv[++i];
      if (!val) throw new Error(`Missing value for ${arg}`);
      return val;
    };
    switch (arg) {
      case '--theme':
        opts.themeName = next();
        break;
      case '--primary':
        opts.overrides.primary = next();
        break;
      case '--frame':
        opts.overrides.frame = next();
        break;
      case '--text':
        opts.overrides.text = next();
        break;
      case '--bg':
        opts.overrides.bg = next();
        break;
      case '--tile-start':
        opts.overrides.tileStart = next();
        break;
      case '--tile-end':
        opts.overrides.tileEnd = next();
        break;
      case '--tile-primary':
        opts.overrides.tilePrimary = next();
        break;
      case '--tile-frame':
        opts.overrides.tileFrame = next();
        break;
      case '--out':
        opts.outDir = next();
        break;
      case '--formats':
        opts.formats = new Set(
          next()
            .split(',')
            .map((s) => s.trim().toLowerCase())
            .filter(Boolean),
        );
        break;
      case '--frames':
        opts.frames = Math.max(4, Number.parseInt(next(), 10) || 28);
        break;
      case '--duration':
        opts.durationMs = Math.max(400, Number.parseInt(next(), 10) || 2800);
        break;
      case '--sync-app-icons':
        opts.syncAppIcons = true;
        break;
      default:
        throw new Error(`Unknown flag: ${arg}`);
    }
  }
  return opts;
}

function ensureDir(dir: string): void {
  mkdirSync(dir, { recursive: true });
}

function writeText(path: string, content: string): void {
  writeFileSync(path, content, 'utf8');
}

function writeBin(path: string, bytes: Uint8Array): void {
  writeFileSync(path, bytes);
}

interface RasterResult {
  png?: Uint8Array;
  webp?: Uint8Array;
  rgba?: Uint8Array;
  width: number;
  height: number;
}

async function rasterizeSvg(
  page: Page,
  svg: string,
  width: number,
  height: number,
  want: { png?: boolean; webp?: boolean; rgba?: boolean; background?: string },
): Promise<RasterResult> {
  const result = await page.evaluate(
    async ({ svgStr, w, h, wantPng, wantWebp, wantRgba, bg }) => {
      const canvas = document.createElement('canvas');
      canvas.width = w;
      canvas.height = h;
      const ctx = canvas.getContext('2d');
      if (!ctx) throw new Error('2D canvas unavailable');
      ctx.clearRect(0, 0, w, h);
      if (bg) {
        ctx.fillStyle = bg;
        ctx.fillRect(0, 0, w, h);
      }

      const blob = new Blob([svgStr], { type: 'image/svg+xml;charset=utf-8' });
      const url = URL.createObjectURL(blob);
      try {
        const img = new Image();
        img.width = w;
        img.height = h;
        await new Promise<void>((res, rej) => {
          img.onload = () => res();
          img.onerror = () => rej(new Error('Failed to load SVG into Image'));
          img.src = url;
        });
        ctx.drawImage(img, 0, 0, w, h);
      } finally {
        URL.revokeObjectURL(url);
      }

      const toBytes = (dataUrl: string): number[] => {
        const b64 = dataUrl.split(',')[1] || '';
        const bin = atob(b64);
        const arr = new Array<number>(bin.length);
        for (let i = 0; i < bin.length; i++) arr[i] = bin.charCodeAt(i);
        return arr;
      };

      return {
        png: wantPng ? toBytes(canvas.toDataURL('image/png')) : undefined,
        webp: wantWebp ? toBytes(canvas.toDataURL('image/webp', 0.94)) : undefined,
        rgba: wantRgba ? Array.from(ctx.getImageData(0, 0, w, h).data) : undefined,
      };
    },
    {
      svgStr: svg,
      w: width,
      h: height,
      wantPng: Boolean(want.png),
      wantWebp: Boolean(want.webp),
      wantRgba: Boolean(want.rgba),
      bg: want.background,
    },
  );

  return {
    png: result.png ? new Uint8Array(result.png) : undefined,
    webp: result.webp ? new Uint8Array(result.webp) : undefined,
    rgba: result.rgba ? new Uint8Array(result.rgba) : undefined,
    width,
    height,
  };
}

function buildManifestReadme(themes: BrandTheme[], opts: CliOptions): string {
  const names = themes.map((t) => `\`${t.name}\``).join(', ');
  return `# Sandbox-It Brand Assets (Isometric Vault)

Generated by \`scripts/generate-brand-assets.ts\` from the single-source parametric module \`scripts/brand-logo.ts\`.

Themes included: ${names}.

## Directory layout

- \`svg/\` — Master vector marks, app icon tile, horizontal/stacked lockups, and 5-state system tray icons.
- \`png/\` — Rasterized transparent PNGs across \`16, 22, 24, 32, 48, 64, 128, 256, 512, 1024\`px.
- \`webp/\` — Compressed WebP variants for web/docs.
- \`icons/\` — Multi-resolution \`sandbox-it.ico\` and \`sandbox-it.icns\`.
- \`animated/\` — Self-contained animated SVGs, infinitely looping APNGs (transparent), and GIF89a (theme background).

## Regenerate

\`\`\`bash
pnpm brand:build
# Or also sync Tauri app icons and web favicons:
bun scripts/generate-brand-assets.ts --sync-app-icons
# Custom theme example:
bun scripts/generate-brand-assets.ts --theme nord --primary '#88c0d0' --frame '#eceff4' --text '#eceff4' --bg '#2e3440' --out assets/brand-nord
\`\`\`

Animation parameters used: ${opts.frames} frames over ${opts.durationMs}ms (infinite loop).
`;
}

async function main() {
  const opts = parseArgs(process.argv.slice(2));
  const outRoot = resolve(opts.outDir);

  const hasCustomOverrides = Object.keys(opts.overrides).length > 0;
  const themes: BrandTheme[] =
    opts.themeName || hasCustomOverrides
      ? [resolveBrandTheme(opts.themeName ?? 'dark', { ...opts.overrides, name: opts.themeName ?? 'custom' })]
      : [BRAND_THEMES.dark, BRAND_THEMES.light, BRAND_THEMES['mono-light'], BRAND_THEMES['mono-dark']];

  const primaryThemes = themes.filter((t) => t.name !== 'mono-light' && t.name !== 'mono-dark');
  const iconTheme = primaryThemes[0] ?? themes[0];

  const dirs = {
    svg: join(outRoot, 'svg'),
    png: join(outRoot, 'png'),
    webp: join(outRoot, 'webp'),
    icons: join(outRoot, 'icons'),
    animated: join(outRoot, 'animated'),
  };

  if (opts.formats.has('svg')) ensureDir(dirs.svg);
  if (opts.formats.has('png')) ensureDir(dirs.png);
  if (opts.formats.has('webp')) ensureDir(dirs.webp);
  if (opts.formats.has('ico') || opts.formats.has('icns')) ensureDir(dirs.icons);
  if (opts.formats.has('svg') || opts.formats.has('apng') || opts.formats.has('gif')) {
    ensureDir(dirs.animated);
  }

  const browser = await chromium.launch();
  try {
    const page = await browser.newPage();
    await page.setContent('<!doctype html><html><body></body></html>');

    const trayStates: TrayStateName[] = ['idle', 'strict', 'balanced', 'attention', 'bypassed'];
    const markSizes = [16, 22, 24, 32, 48, 64, 128, 256, 512, 1024];
    const appIconSizes = [16, 32, 48, 64, 128, 256, 512, 1024];
    const lockupWidths = [256, 512, 1024];
    const traySizes = [16, 22, 32, 64];

    // 1. Marks, Lockups, Tray SVGs + PNGs + WebPs
    for (const theme of themes) {
      const isMono = theme.name.startsWith('mono-');
      const markSvg = renderMarkSvg(theme, { size: 64, mono: isMono });
      const horizSvg = renderHorizontalLockupSvg(theme, { width: 240, mono: isMono });
      const stackedSvg = renderStackedLockupSvg(theme, { width: 220, mono: isMono });

      if (opts.formats.has('svg')) {
        writeText(join(dirs.svg, `mark-${theme.name}.svg`), markSvg);
        writeText(join(dirs.svg, `lockup-horizontal-${theme.name}.svg`), horizSvg);
        writeText(join(dirs.svg, `lockup-stacked-${theme.name}.svg`), stackedSvg);
      }

      if (opts.formats.has('png') || opts.formats.has('webp')) {
        for (const s of markSizes) {
          const wantPng = opts.formats.has('png');
          const wantWebp = !isMono && opts.formats.has('webp') && [64, 256, 512].includes(s);
          if (!wantPng && !wantWebp) continue;
          const svg = renderMarkSvg(theme, { size: s, mono: isMono });
          const r = await rasterizeSvg(page, svg, s, s, { png: wantPng, webp: wantWebp });
          if (wantPng && r.png) writeBin(join(dirs.png, `mark-${theme.name}-${s}.png`), r.png);
          if (wantWebp && r.webp) writeBin(join(dirs.webp, `mark-${theme.name}-${s}.webp`), r.webp);
        }
      }

      if (!isMono && (opts.formats.has('png') || opts.formats.has('webp'))) {
        for (const w of lockupWidths) {
          const hh = Math.round((w * 64) / 240);
          const sh = Math.round((w * 160) / 220);
          const wantPng = opts.formats.has('png');
          const wantWebp = opts.formats.has('webp') && [512, 1024].includes(w);
          const hr = await rasterizeSvg(page, renderHorizontalLockupSvg(theme, { width: w }), w, hh, {
            png: wantPng,
            webp: wantWebp,
          });
          const sr = await rasterizeSvg(page, renderStackedLockupSvg(theme, { width: w }), w, sh, {
            png: wantPng,
            webp: wantWebp,
          });
          if (wantPng && hr.png) writeBin(join(dirs.png, `lockup-horizontal-${theme.name}-${w}.png`), hr.png);
          if (wantWebp && hr.webp) writeBin(join(dirs.webp, `lockup-horizontal-${theme.name}-${w}.webp`), hr.webp);
          if (wantPng && sr.png) writeBin(join(dirs.png, `lockup-stacked-${theme.name}-${w}.png`), sr.png);
          if (wantWebp && sr.webp) writeBin(join(dirs.webp, `lockup-stacked-${theme.name}-${w}.webp`), sr.webp);
        }
      }
    }

    // 2. Tray icons (mono-light for dark panels, mono-dark for light panels)
    const trayPairs = [
      { label: 'dark', theme: BRAND_THEMES['mono-light'], dotBg: '#181b22' },
      { label: 'light', theme: BRAND_THEMES['mono-dark'], dotBg: '#e4e4e7' },
    ];
    if (!opts.themeName || opts.themeName === 'dark' || opts.themeName === 'light') {
      for (const pair of trayPairs) {
        for (const st of trayStates) {
          const traySvg = renderMarkSvg(pair.theme, {
            size: 22,
            mono: true,
            trayState: st,
            dotBg: pair.dotBg,
          });
          if (opts.formats.has('svg')) {
            writeText(join(dirs.svg, `tray-${st}-${pair.label}.svg`), traySvg);
          }
          if (opts.formats.has('png')) {
            for (const s of traySizes) {
              const r = await rasterizeSvg(page, traySvg, s, s, { png: true });
              if (r.png) writeBin(join(dirs.png, `tray-${st}-${pair.label}-${s}.png`), r.png);
            }
          }
        }
      }
    }

    // 3. App Icon Tile + ICO + ICNS
    const appIconSvg = renderAppIconSvg(iconTheme, 1024);
    if (opts.formats.has('svg')) {
      writeText(join(dirs.svg, 'app-icon.svg'), appIconSvg);
    }

    const appIconPngs = new Map<number, Uint8Array>();
    const needAppIconPngs =
      opts.formats.has('png') ||
      opts.formats.has('webp') ||
      opts.formats.has('ico') ||
      opts.formats.has('icns') ||
      opts.syncAppIcons;

    if (needAppIconPngs) {
      const sizesToRender = new Set([...appIconSizes, 24]);
      for (const s of [...sizesToRender].sort((a, b) => a - b)) {
        const wantWebp = opts.formats.has('webp') && [128, 256, 512].includes(s);
        const r = await rasterizeSvg(page, renderAppIconSvg(iconTheme, s), s, s, {
          png: true,
          webp: wantWebp,
        });
        if (r.png) {
          appIconPngs.set(s, r.png);
          if (opts.formats.has('png') && appIconSizes.includes(s)) {
            writeBin(join(dirs.png, `app-icon-${s}.png`), r.png);
          }
        }
        if (wantWebp && r.webp) {
          writeBin(join(dirs.webp, `app-icon-${s}.webp`), r.webp);
        }
      }
    }

    let icoBytes: Uint8Array | undefined;
    if (opts.formats.has('ico') || opts.syncAppIcons) {
      const icoSizes = [16, 24, 32, 48, 64, 128, 256];
      icoBytes = encodeIco(icoSizes.map((s) => ({ size: s, png: appIconPngs.get(s)! })));
      if (opts.formats.has('ico')) writeBin(join(dirs.icons, 'sandbox-it.ico'), icoBytes);
    }

    let icnsBytes: Uint8Array | undefined;
    if (opts.formats.has('icns') || opts.syncAppIcons) {
      const icnsSizes: Array<16 | 32 | 64 | 128 | 256 | 512 | 1024> = [
        16, 32, 64, 128, 256, 512, 1024,
      ];
      icnsBytes = encodeIcns(icnsSizes.map((s) => ({ size: s, png: appIconPngs.get(s)! })));
      if (opts.formats.has('icns')) writeBin(join(dirs.icons, 'sandbox-it.icns'), icnsBytes);
    }

    // 4. Animated SVG + APNG + GIF89a
    const delayMs = Math.round(opts.durationMs / opts.frames);
    for (const theme of primaryThemes) {
      if (opts.formats.has('svg')) {
        writeText(join(dirs.animated, `mark-${theme.name}.svg`), renderAnimatedSvg(theme, { variant: 'mark' }));
        writeText(
          join(dirs.animated, `stacked-${theme.name}.svg`),
          renderAnimatedSvg(theme, { variant: 'stacked' }),
        );
      }

      if (opts.formats.has('apng') || opts.formats.has('gif')) {
        const markPngFrames: Uint8Array[] = [];
        const markGifFrames: Array<{ width: number; height: number; rgba: Uint8Array }> = [];
        const stackedPngFrames: Uint8Array[] = [];
        const stackedGifFrames: Array<{ width: number; height: number; rgba: Uint8Array }> = [];

        const stackedGifW = 320;
        const stackedGifH = Math.round((stackedGifW * 160) / 220);
        const stackedApngW = 512;
        const stackedApngH = Math.round((stackedApngW * 160) / 220);

        for (let i = 0; i < opts.frames; i++) {
          const phase = i / opts.frames;
          const mSvg = renderAnimatedFrameSvg(theme, phase, { variant: 'mark', size: 256 });
          if (opts.formats.has('apng')) {
            const mr = await rasterizeSvg(page, mSvg, 256, 256, { png: true });
            if (mr.png) markPngFrames.push(mr.png);
          }
          if (opts.formats.has('gif')) {
            const mgr = await rasterizeSvg(page, mSvg, 256, 256, {
              rgba: true,
              background: theme.bg,
            });
            if (mgr.rgba) markGifFrames.push({ width: 256, height: 256, rgba: mgr.rgba });
          }

          if (opts.formats.has('apng')) {
            const sSvg = renderAnimatedFrameSvg(theme, phase, { variant: 'stacked', size: stackedApngW });
            const sr = await rasterizeSvg(page, sSvg, stackedApngW, stackedApngH, { png: true });
            if (sr.png) stackedPngFrames.push(sr.png);
          }
          if (opts.formats.has('gif')) {
            const sgSvg = renderAnimatedFrameSvg(theme, phase, { variant: 'stacked', size: stackedGifW });
            const sgr = await rasterizeSvg(page, sgSvg, stackedGifW, stackedGifH, {
              rgba: true,
              background: theme.bg,
            });
            if (sgr.rgba) stackedGifFrames.push({ width: stackedGifW, height: stackedGifH, rgba: sgr.rgba });
          }
        }

        if (opts.formats.has('apng')) {
          writeBin(join(dirs.animated, `mark-${theme.name}-256.png`), encodeApng(markPngFrames, delayMs));
          writeBin(
            join(dirs.animated, `stacked-${theme.name}-512.png`),
            encodeApng(stackedPngFrames, delayMs),
          );
        }
        if (opts.formats.has('gif')) {
          writeBin(join(dirs.animated, `mark-${theme.name}-256.gif`), encodeGif(markGifFrames, delayMs));
          writeBin(
            join(dirs.animated, `stacked-${theme.name}-320.gif`),
            encodeGif(stackedGifFrames, delayMs),
          );
        }
      }
    }

    // 5. Optional sync into src-tauri/icons and public/favicon.{svg,ico}
    if (opts.syncAppIcons) {
      const tauriIconsDir = resolve('src-tauri/icons');
      ensureDir(tauriIconsDir);
      writeBin(join(tauriIconsDir, '32x32.png'), appIconPngs.get(32)!);
      writeBin(join(tauriIconsDir, '64x64.png'), appIconPngs.get(64)!);
      writeBin(join(tauriIconsDir, '128x128.png'), appIconPngs.get(128)!);
      writeBin(join(tauriIconsDir, '128x128@2x.png'), appIconPngs.get(256)!);
      writeBin(join(tauriIconsDir, 'icon.png'), appIconPngs.get(512)!);
      if (icoBytes) writeBin(join(tauriIconsDir, 'icon.ico'), icoBytes);
      if (icnsBytes) writeBin(join(tauriIconsDir, 'icon.icns'), icnsBytes);

      const publicDir = resolve('public');
      ensureDir(publicDir);
      writeText(join(publicDir, 'favicon.svg'), renderAppIconSvg(iconTheme, 64));
      if (icoBytes) writeBin(join(publicDir, 'favicon.ico'), icoBytes);
    }

    writeText(join(outRoot, 'README.md'), buildManifestReadme(themes, opts));
    console.log(`Generated Sandbox-It brand assets in ${outRoot}`);
  } finally {
    await browser.close();
  }
}

await main();
