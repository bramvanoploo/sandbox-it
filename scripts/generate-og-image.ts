import { mkdirSync, readFileSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { chromium } from '@playwright/test';

const repoRoot = resolve(import.meta.dir, '..');
const { version } = JSON.parse(readFileSync(resolve(repoRoot, 'package.json'), 'utf8')) as {
  version: string;
};
const heroPath = resolve(repoRoot, 'website/public/screenshots/dark/hero-overview.png');
const heroDataUri = `data:image/png;base64,${readFileSync(heroPath).toString('base64')}`;
const outPath = resolve(repoRoot, 'website/public/og-image.png');
mkdirSync(dirname(outPath), { recursive: true });

const html = `<!doctype html>
<html lang="en">
  <head>
    <meta charset="UTF-8" />
    <style>
      * {
        box-sizing: border-box;
        margin: 0;
        padding: 0;
      }
      html,
      body {
        width: 1200px;
        height: 630px;
        overflow: hidden;
        background: #0b0e12;
        color: #f4f4f5;
        font-family: system-ui, -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, sans-serif;
      }
      .canvas {
        position: relative;
        width: 1200px;
        height: 630px;
        display: flex;
        align-items: center;
        overflow: hidden;
        background:
          radial-gradient(640px 420px at 78% 54%, rgba(59, 130, 246, 0.22), transparent 72%),
          radial-gradient(rgba(244, 244, 245, 0.14) 1px, transparent 1px),
          #0b0e12;
        background-size: auto, 24px 24px, auto;
      }
      .left {
        position: relative;
        z-index: 2;
        width: 560px;
        padding: 0 28px 0 64px;
        display: flex;
        flex-direction: column;
        gap: 22px;
      }
      .brand {
        display: inline-flex;
        align-items: center;
        gap: 14px;
      }
      .wordmark {
        font-size: 28px;
        font-weight: 700;
        letter-spacing: -0.025em;
        line-height: 1;
      }
      .hyphen {
        color: #3b82f6;
      }
      h1 {
        font-size: 46px;
        font-weight: 800;
        line-height: 1.09;
        letter-spacing: -0.03em;
        color: #f4f4f5;
      }
      p {
        font-size: 20px;
        line-height: 1.45;
        color: #a1a1aa;
        max-width: 450px;
      }
      .meta {
        display: inline-flex;
        align-items: center;
        gap: 10px;
        align-self: flex-start;
        padding: 8px 16px;
        border-radius: 9999px;
        border: 1px solid #313847;
        background: rgba(22, 25, 32, 0.9);
        font-size: 14px;
        font-weight: 600;
        color: #d4d4d8;
      }
      .dot {
        width: 8px;
        height: 8px;
        border-radius: 9999px;
        background: #22c55e;
      }
      .domain {
        font-size: 15px;
        font-weight: 500;
        color: #60a5fa;
        letter-spacing: -0.01em;
      }
      .right {
        position: absolute;
        top: 66px;
        right: -96px;
        width: 720px;
        border-radius: 14px;
        overflow: hidden;
        border: 1px solid #313847;
        background: #161920;
        box-shadow: 0 28px 60px rgba(0, 0, 0, 0.55);
      }
      .bar {
        height: 30px;
        display: flex;
        align-items: center;
        gap: 6px;
        padding: 0 12px;
        border-bottom: 1px solid #313847;
        background: #20242e;
      }
      .bar-dot {
        width: 9px;
        height: 9px;
        border-radius: 9999px;
        background: #3f4656;
      }
      .bar-title {
        margin-left: 10px;
        font-size: 11px;
        font-weight: 500;
        color: #a1a1aa;
      }
      .shot {
        display: block;
        width: 100%;
        height: auto;
      }
    </style>
  </head>
  <body>
    <div class="canvas">
      <div class="left">
        <div class="brand">
          <svg width="52" height="52" viewBox="0 0 64 64" fill="none" xmlns="http://www.w3.org/2000/svg">
            <polygon points="32,7 53.65,19.5 53.65,44.5 32,57 10.35,44.5 10.35,19.5" stroke="#f4f4f5" stroke-width="3.9" stroke-linejoin="round" />
            <path d="M32 7V19.5M53.65 44.5L42.8 38.25M10.35 44.5L21.2 38.25" stroke="#f4f4f5" stroke-opacity="0.28" stroke-width="2.1" stroke-linecap="round" />
            <polygon points="32,19.5 42.8,25.75 32,32 21.2,25.75" fill="#3b82f6" fill-opacity="0.9" />
            <polygon points="21.2,25.75 32,32 32,44.5 21.2,38.25" fill="#3b82f6" fill-opacity="0.6" />
            <polygon points="42.8,25.75 32,32 32,44.5 42.8,38.25" fill="#3b82f6" />
          </svg>
          <span class="wordmark">Sandbox<span class="hyphen">-</span>It</span>
        </div>

        <h1>Control what your apps—and AI agents—can touch.</h1>
        <p>One-click least-privilege sandboxing for Linux, WSL2 &amp; macOS.</p>

        <div class="meta">
          <span class="dot"></span>
          <span>v${version} · Open Source (GPL-2.0)</span>
        </div>
        <span class="domain">sandbox-it.sudo.systems</span>
      </div>

      <div class="right">
        <div class="bar">
          <span class="bar-dot"></span>
          <span class="bar-dot"></span>
          <span class="bar-dot"></span>
          <span class="bar-title">Sandbox-It — Protected Session</span>
        </div>
        <img class="shot" src="${heroDataUri}" alt="Sandbox-It protected session" />
      </div>
    </div>
  </body>
</html>`;

const browser = await chromium.launch();
try {
  const page = await browser.newPage({ viewport: { width: 1200, height: 630 }, deviceScaleFactor: 1 });
  await page.setContent(html, { waitUntil: 'load' });
  await page.screenshot({ path: outPath });
  console.log(`Generated ${outPath} (1200x630) for v${version}`);
} finally {
  await browser.close();
}
