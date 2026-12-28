import { copyFileSync, existsSync, readFileSync, writeFileSync } from 'node:fs';
import { extname, resolve } from 'node:path';
import { fileURLToPath, URL } from 'node:url';
import { defineConfig, type Plugin } from 'vite';
import { svelte } from '@sveltejs/vite-plugin-svelte';
import tailwindcss from '@tailwindcss/vite';
import { resolveReleaseInfo, type ReleaseInfo } from './scripts/release-info';

const websiteRoot = fileURLToPath(new URL('.', import.meta.url));
const repoRoot = resolve(websiteRoot, '..');
const rootPublicDir = resolve(repoRoot, 'public');
const svelteConfigFile = resolve(repoRoot, 'svelte.config.js');
const outDir = resolve(websiteRoot, 'dist');
const CUSTOM_DOMAIN = 'sandbox-it.sudo.systems';
const SHARED_PUBLIC_FILES = ['splash-wave-grid.js', 'favicon.svg', 'favicon.ico'] as const;

const MIME_TYPES: Record<string, string> = {
  '.js': 'application/javascript; charset=utf-8',
  '.svg': 'image/svg+xml',
  '.ico': 'image/x-icon',
};

const { version: rootVersion } = JSON.parse(
  readFileSync(resolve(repoRoot, 'package.json'), 'utf8'),
) as { version: string };

const VIRTUAL_RELEASE_ID = 'virtual:release-info';
const RESOLVED_VIRTUAL_RELEASE_ID = '\0' + VIRTUAL_RELEASE_ID;

function sharedPublicAssetsPlugin(): Plugin {
  return {
    name: 'sandbox-it-shared-public-assets',
    configureServer(server) {
      server.middlewares.use((req, res, next) => {
        const urlPath = req.url?.split('?')[0] ?? '';
        const name = urlPath.startsWith('/') ? urlPath.slice(1) : urlPath;
        if (!SHARED_PUBLIC_FILES.includes(name as (typeof SHARED_PUBLIC_FILES)[number])) {
          next();
          return;
        }
        const filePath = resolve(rootPublicDir, name);
        if (!existsSync(filePath)) {
          next();
          return;
        }
        res.setHeader('Content-Type', MIME_TYPES[extname(name)] ?? 'application/octet-stream');
        res.end(readFileSync(filePath));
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
      writeFileSync(resolve(outDir, 'CNAME'), `${CUSTOM_DOMAIN}\n`, 'utf8');
      const indexHtml = resolve(outDir, 'index.html');
      if (existsSync(indexHtml)) {
        copyFileSync(indexHtml, resolve(outDir, '404.html'));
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
        name: 'sandbox-it-inject-app-version',
        transformIndexHtml(html: string) {
          return html.replace(/%APP_VERSION%/g, releaseInfo.version);
        },
      },
      sharedPublicAssetsPlugin(),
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
