import { copyFileSync, existsSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { extname, resolve } from 'node:path';
import { fileURLToPath, URL } from 'node:url';
import { defineConfig, type Plugin } from 'vite';
import { svelte } from '@sveltejs/vite-plugin-svelte';
import tailwindcss from '@tailwindcss/vite';
import { resolveReleaseInfo, type ReleaseInfo } from './scripts/release-info';
import {
  applyRouteSeoToHtml,
  buildRobotsTxt,
  buildSitemapXml,
  type SeoRouteId,
} from './scripts/seo';

const websiteRoot = fileURLToPath(new URL('.', import.meta.url));
const repoRoot = resolve(websiteRoot, '..');
const rootPublicDir = resolve(repoRoot, 'public');
const iconsDir = resolve(repoRoot, 'src-tauri/icons');
const svelteConfigFile = resolve(repoRoot, 'svelte.config.js');
const outDir = resolve(websiteRoot, 'dist');
const CUSTOM_DOMAIN = 'sandbox-it.sudo.systems';
const SHARED_PUBLIC_FILES = ['splash-wave-grid.js', 'favicon.svg', 'favicon.ico'] as const;
const SHARED_ICON_FILES: ReadonlyArray<{ src: string; dest: string }> = [
  { src: '128x128@2x.png', dest: 'apple-touch-icon.png' },
  { src: 'icon.png', dest: 'icon-512.png' },
];
const SUBROUTES: readonly Exclude<SeoRouteId, 'home'>[] = ['walkthrough', 'features', 'download'];

const MIME_TYPES: Record<string, string> = {
  '.js': 'application/javascript; charset=utf-8',
  '.svg': 'image/svg+xml',
  '.ico': 'image/x-icon',
  '.png': 'image/png',
};

const { version: rootVersion } = JSON.parse(
  readFileSync(resolve(repoRoot, 'package.json'), 'utf8'),
) as { version: string };

const VIRTUAL_RELEASE_ID = 'virtual:release-info';
const RESOLVED_VIRTUAL_RELEASE_ID = '\0' + VIRTUAL_RELEASE_ID;

function sharedAssetsAndSeoPlugin(releaseInfo: ReleaseInfo): Plugin {
  return {
    name: 'sandbox-it-shared-assets-and-seo',
    configureServer(server) {
      server.middlewares.use((req, res, next) => {
        const urlPath = req.url?.split('?')[0] ?? '';
        const name = urlPath.startsWith('/') ? urlPath.slice(1) : urlPath;

        if (SHARED_PUBLIC_FILES.includes(name as (typeof SHARED_PUBLIC_FILES)[number])) {
          const filePath = resolve(rootPublicDir, name);
          if (existsSync(filePath)) {
            res.setHeader('Content-Type', MIME_TYPES[extname(name)] ?? 'application/octet-stream');
            res.end(readFileSync(filePath));
            return;
          }
        }

        const iconMap = SHARED_ICON_FILES.find((i) => i.dest === name);
        if (iconMap) {
          const filePath = resolve(iconsDir, iconMap.src);
          if (existsSync(filePath)) {
            res.setHeader('Content-Type', 'image/png');
            res.end(readFileSync(filePath));
            return;
          }
        }

        if (name === 'robots.txt') {
          res.setHeader('Content-Type', 'text/plain; charset=utf-8');
          res.end(buildRobotsTxt());
          return;
        }

        if (name === 'sitemap.xml') {
          res.setHeader('Content-Type', 'application/xml; charset=utf-8');
          res.end(buildSitemapXml(new Date().toISOString().slice(0, 10)));
          return;
        }

        next();
      });
    },
    closeBundle() {
      if (!existsSync(outDir)) return;

      for (const name of SHARED_PUBLIC_FILES) {
        const src = resolve(rootPublicDir, name);
        if (existsSync(src)) {
          copyFileSync(src, resolve(outDir, name));
        }
      }

      for (const icon of SHARED_ICON_FILES) {
        const src = resolve(iconsDir, icon.src);
        if (existsSync(src)) {
          copyFileSync(src, resolve(outDir, icon.dest));
        }
      }

      writeFileSync(resolve(outDir, 'CNAME'), `${CUSTOM_DOMAIN}\n`, 'utf8');
      writeFileSync(resolve(outDir, 'robots.txt'), buildRobotsTxt(), 'utf8');
      writeFileSync(
        resolve(outDir, 'sitemap.xml'),
        buildSitemapXml(new Date().toISOString().slice(0, 10)),
        'utf8',
      );

      const indexHtmlPath = resolve(outDir, 'index.html');
      if (existsSync(indexHtmlPath)) {
        const baseHtml = readFileSync(indexHtmlPath, 'utf8');
        for (const route of SUBROUTES) {
          const dir = resolve(outDir, route);
          mkdirSync(dir, { recursive: true });
          const routeHtml = applyRouteSeoToHtml(
            baseHtml,
            route,
            releaseInfo.version,
            releaseInfo.releaseUrl,
          );
          writeFileSync(resolve(dir, 'index.html'), routeHtml, 'utf8');
        }

        const notFoundHtml = applyRouteSeoToHtml(
          baseHtml,
          'home',
          releaseInfo.version,
          releaseInfo.releaseUrl,
          { noindex: true },
        );
        writeFileSync(resolve(outDir, '404.html'), notFoundHtml, 'utf8');
      }
    },
  };
}

export default defineConfig(async () => {
  const releaseInfo: ReleaseInfo = await resolveReleaseInfo(rootVersion);

  return {
    root: websiteRoot,
    base: '/',
    plugins: [
      tailwindcss(),
      svelte({
        configFile: svelteConfigFile,
      }),
      {
        name: 'sandbox-it-release-info',
        resolveId(id: string) {
          if (id === VIRTUAL_RELEASE_ID) return RESOLVED_VIRTUAL_RELEASE_ID;
        },
        load(id: string) {
          if (id === RESOLVED_VIRTUAL_RELEASE_ID) {
            return `export const releaseInfo = ${JSON.stringify(releaseInfo)};`;
          }
        },
      },
      {
        name: 'sandbox-it-inject-app-version-and-seo',
        transformIndexHtml(html: string) {
          const withVersion = html.replace(/%APP_VERSION%/g, releaseInfo.version);
          return applyRouteSeoToHtml(
            withVersion,
            'home',
            releaseInfo.version,
            releaseInfo.releaseUrl,
          );
        },
      },
      sharedAssetsAndSeoPlugin(releaseInfo),
    ],
    resolve: {
      alias: {
        $web: fileURLToPath(new URL('./src', import.meta.url)),
      },
    },
    build: {
      outDir: 'dist',
      emptyOutDir: true,
    },
    server: {
      port: 4174,
      strictPort: false,
      fs: {
        allow: [repoRoot],
      },
    },
    preview: {
      port: 4175,
      strictPort: false,
    },
  };
});
