/**
 * Compiles catalog/apps/<letter>/<id>.toml into src-tauri/resources/catalog.db.
 * Run with Bun: `bun scripts/build-catalog.ts [--validate-only]`.
 */
import { Database } from 'bun:sqlite';
import { mkdir, readdir } from 'node:fs/promises';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';
import { z } from 'zod';

// Mirrors scripts/build-sidecar.sh: override the sibling checkout location via SANDBOX_RUNTIME_DIR.
const RUNTIME_DIR =
  process.env.SANDBOX_RUNTIME_DIR ??
  resolve(dirname(fileURLToPath(import.meta.url)), '../../sandbox-runtime');
const { SandboxRuntimeConfigSchema } = await import(
  pathToFileURL(join(RUNTIME_DIR, 'src/sandbox/sandbox-config.js')).href
);

export const CATEGORIES = [
  'ai-agent',
  'web-browser',
  'audio-production',
  'video-creative',
  'productivity-chat',
  'system-utility',
  'desktop-utility',
  'cli-tool',
  'background-service',
] as const;
export type Category = (typeof CATEGORIES)[number];

export const CAPABILITY_KEYS = [
  'display',
  'gpu',
  'audioPlayback',
  'audioCapture',
  'videoCapture',
  'desktopPortals',
  'clipboard',
  'pty',
] as const;
export type CapabilityKey = (typeof CAPABILITY_KEYS)[number];

// Distro wrappers and desktop-environment launchers are never canonical upstream identifiers.
const WRAPPER_RE =
  /(omarchy|manjaro|garuda|cachyos|endeavouros|zorin|peppermint|mint-|arch-|fedora-|ubuntu-|debian-|suse-|gentoo-|void-|wsl-|sandbox-it-)/i;

const matchSchema = z
  .object({
    desktop_ids: z.array(z.string().min(1)).default([]),
    flatpak_ids: z.array(z.string().min(1)).default([]),
    bundle_ids: z.array(z.string().min(1)).default([]),
    binaries: z.array(z.string().min(1)).default([]),
  })
  .strict();

const defaultsSchema = z
  .object({
    chromium_proxy_hint: z.boolean().optional(),
    working_dir: z.string().optional(),
    extra_allow_write: z.array(z.string().min(1)).default([]),
    extra_allowed_domains: z.array(z.string().min(1)).default([]),
    own_data_dirs: z.array(z.string().min(1)).default([]),
    note: z.string().optional(),
    extra_capabilities: z.record(z.enum(CAPABILITY_KEYS), z.boolean()).optional(),
  })
  .strict();

const entrySchema = z
  .object({
    id: z.string().regex(/^[a-z0-9][a-z0-9-]*$/),
    name: z.string().min(1),
    category: z.enum(CATEGORIES),
    app_type: z.enum(['gui', 'tui', 'cli']),
    tier: z.enum(['curated', 'generated']),
    match: matchSchema,
    defaults: defaultsSchema.optional(),
    presets: z.record(z.string(), z.object({ summary: z.string() }).strict()).optional(),
  })
  .strict();

type CatalogEntry = z.infer<typeof entrySchema>;
export type CatalogDefaults = CatalogEntry['defaults'];

export function validateEntry(raw: unknown): string[] {
  const parsed = entrySchema.safeParse(raw);
  if (!parsed.success) {
    return parsed.error.issues.map((issue) => `${issue.path.join('.') || '(root)'}: ${issue.message}`);
  }
  const entry = parsed.data;
  const errors: string[] = [];

  const matchCount =
    entry.match.desktop_ids.length +
    entry.match.flatpak_ids.length +
    entry.match.bundle_ids.length +
    entry.match.binaries.length;
  if (matchCount === 0) errors.push('match must contain at least one identifier');

  const allValues = [
    ...entry.match.desktop_ids,
    ...entry.match.flatpak_ids,
    ...entry.match.bundle_ids,
    ...entry.match.binaries,
  ];
  for (const value of allValues) {
    if (WRAPPER_RE.test(value)) {
      errors.push(`matcher '${value}' looks like a distro/DE wrapper; use canonical upstream identifiers only`);
    }
  }

  const categoryPresets = PRESET_IDS[entry.category];
  for (const presetId of Object.keys(entry.presets ?? {})) {
    if (!categoryPresets.includes(presetId)) {
      errors.push(`preset override '${presetId}' does not exist for category '${entry.category}'`);
    }
  }

  return errors;
}

export type MatcherKind = 'desktop_id' | 'flatpak_id' | 'bundle_id' | 'binary';

export function normalizeMatcher(kind: MatcherKind, value: string): string {
  let v = value.trim().toLowerCase();
  if (kind === 'desktop_id' && v.endsWith('.desktop')) v = v.slice(0, -'.desktop'.length);
  if (kind === 'binary') {
    const idx = v.lastIndexOf('/');
    if (idx >= 0) v = v.slice(idx + 1);
  }
  return v;
}

export function checkCollisions(entries: CatalogEntry[]): string[] {
  const seen = new Map<string, string>();
  const idsSeen = new Map<string, number>();
  const errors: string[] = [];
  for (let i = 0; i < entries.length; i++) {
    const entry = entries[i];
    const firstIdAt = idsSeen.get(entry.id);
    if (firstIdAt === undefined) idsSeen.set(entry.id, i);
    else errors.push(`id '${entry.id}' is duplicated (entries #${firstIdAt} and #${i})`);
    const pairs: Array<[MatcherKind, string]> = [
      ...entry.match.desktop_ids.map((v) => ['desktop_id', v] as [MatcherKind, string]),
      ...entry.match.flatpak_ids.map((v) => ['flatpak_id', v] as [MatcherKind, string]),
      ...entry.match.bundle_ids.map((v) => ['bundle_id', v] as [MatcherKind, string]),
      ...entry.match.binaries.map((v) => ['binary', v] as [MatcherKind, string]),
    ];
    for (const [kind, value] of pairs) {
      const key = `${kind}:${normalizeMatcher(kind, value)}`;
      const existing = seen.get(key);
      if (existing) {
        errors.push(`matcher '${key}' collides between '${existing}' and '${entry.id}'`);
      } else {
        seen.set(key, entry.id);
      }
    }
  }
  return errors;
}

// ---------------------------------------------------------------------------
// Mirror of src-tauri/src/profiles/presets.rs (build_preset_sandbox).
// Rust stays the runtime authority; scripts/presets-parity.test.ts checks
// that this mirror's preset ids match the Rust definitions.
// ---------------------------------------------------------------------------

const BASELINE_DENY_READ = ['~/.ssh', '~/.aws', '~/.gnupg', '~/.config/gcloud', '~/.kube'];
const BASELINE_DENY_WRITE = ['.env'];

export const PRESET_IDS: Record<Category, string[]> = {
  'ai-agent': ['project-only', 'local-offline', 'full-dev'],
  'web-browser': ['safe-browsing', 'meetings-ready', 'offline-browsing', 'mic-only-browsing'],
  'audio-production': ['offline-studio', 'connected-studio'],
  'video-creative': ['offline-studio', 'streaming-cloud'],
  'productivity-chat': ['documents-offline', 'connected-app', 'calls-ready'],
  'system-utility': ['read-only-inspector', 'local-utility'],
  'desktop-utility': ['offline-app', 'connected-app'],
  'cli-tool': ['offline-readonly', 'offline-readwrite', 'connected-tool'],
  'background-service': ['localhost-only', 'api-connected'],
};

const DEFAULT_FOLDERS: Record<Category, string[]> = {
  'ai-agent': ['~/Projects'],
  'web-browser': ['~/Downloads'],
  'audio-production': ['~/Music'],
  'video-creative': ['~/Videos', '~/Pictures'],
  'productivity-chat': ['~/Documents'],
  'system-utility': ['~/Documents'],
  'desktop-utility': ['~/Documents'],
  'cli-tool': ['~/Projects'],
  'background-service': ['~/Projects'],
};

type RuntimeConfig = Record<string, any>;

function baseFilesystem(folders: string[], includePrimary: boolean): RuntimeConfig {
  const allowWrite = [...(includePrimary ? folders : []), '/tmp'];
  return {
    denyRead: [...BASELINE_DENY_READ],
    allowWrite: [...new Set(allowWrite)],
    denyWrite: [...BASELINE_DENY_WRITE],
  };
}

const offlineNetwork = (): RuntimeConfig => ({ allowedDomains: [], deniedDomains: [] });
const openNetwork = (): RuntimeConfig => ({ disabled: true, allowedDomains: [], deniedDomains: [] });
const allowlistNetwork = (domains: string[], allowLocalBinding?: boolean): RuntimeConfig => ({
  allowedDomains: [...domains],
  deniedDomains: [],
  ...(allowLocalBinding !== undefined ? { allowLocalBinding } : {}),
});

function aiAgentCapabilities(appType: string): RuntimeConfig {
  return appType === 'gui'
    ? { display: true, gpu: true, desktopPortals: true, clipboard: true, pty: true }
    : { pty: true };
}

export function buildPresetConfig(
  category: Category,
  presetId: string,
  appType: string,
  workingDir: string | null,
): RuntimeConfig {
  const folders = workingDir && workingDir.trim() ? [workingDir.trim()] : DEFAULT_FOLDERS[category];
  switch (`${category}/${presetId}`) {
    case 'ai-agent/project-only':
      return {
        capabilities: aiAgentCapabilities(appType),
        network: allowlistNetwork([
          'api.anthropic.com:443',
          'api.openai.com:443',
          'generativelanguage.googleapis.com:443',
        ]),
        filesystem: baseFilesystem(folders, true),
      };
    case 'ai-agent/local-offline':
      return {
        capabilities: aiAgentCapabilities(appType),
        network: allowlistNetwork(['localhost:11434', '127.0.0.1:1234', 'localhost:8080']),
        filesystem: baseFilesystem(folders, true),
      };
    case 'ai-agent/full-dev':
      return {
        capabilities: aiAgentCapabilities(appType),
        network: allowlistNetwork([
          'api.anthropic.com:443',
          'api.openai.com:443',
          'generativelanguage.googleapis.com:443',
          'registry.npmjs.org:443',
          'pypi.org:443',
          'crates.io:443',
          'github.com:443',
        ]),
        filesystem: baseFilesystem(folders, true),
      };
    case 'web-browser/safe-browsing':
      return {
        capabilities: { display: true, gpu: true, audioPlayback: true, desktopPortals: true, clipboard: true },
        network: openNetwork(),
        filesystem: baseFilesystem(folders, true),
      };
    case 'web-browser/meetings-ready':
      return {
        capabilities: {
          display: true,
          gpu: true,
          audioPlayback: true,
          audioCapture: true,
          videoCapture: true,
          desktopPortals: true,
          clipboard: true,
        },
        network: openNetwork(),
        filesystem: baseFilesystem(folders, true),
      };
    case 'web-browser/offline-browsing':
      return {
        capabilities: { display: true, gpu: true, audioPlayback: true, desktopPortals: true, clipboard: true },
        network: offlineNetwork(),
        filesystem: baseFilesystem(folders, true),
      };
    case 'web-browser/mic-only-browsing':
      return {
        capabilities: { display: true, gpu: true, audioPlayback: true, audioCapture: true, desktopPortals: true, clipboard: true },
        network: openNetwork(),
        filesystem: baseFilesystem(folders, true),
      };
    case 'audio-production/offline-studio':
      return {
        capabilities: { display: true, gpu: true, audioPlayback: true, audioCapture: true, desktopPortals: true },
        network: offlineNetwork(),
        filesystem: baseFilesystem(folders, true),
      };
    case 'audio-production/connected-studio':
      return {
        capabilities: { display: true, gpu: true, audioPlayback: true, audioCapture: true, desktopPortals: true },
        network: openNetwork(),
        filesystem: baseFilesystem(folders, true),
      };
    case 'video-creative/offline-studio':
      return {
        capabilities: {
          display: true,
          gpu: true,
          audioPlayback: true,
          audioCapture: true,
          videoCapture: true,
          desktopPortals: true,
        },
        network: offlineNetwork(),
        filesystem: baseFilesystem(folders, true),
      };
    case 'video-creative/streaming-cloud':
      return {
        capabilities: {
          display: true,
          gpu: true,
          audioPlayback: true,
          audioCapture: true,
          videoCapture: true,
          desktopPortals: true,
        },
        network: openNetwork(),
        filesystem: baseFilesystem(folders, true),
      };
    case 'productivity-chat/documents-offline':
      return {
        capabilities: { display: true, gpu: true, audioPlayback: true, desktopPortals: true, clipboard: true },
        network: offlineNetwork(),
        filesystem: baseFilesystem(folders, true),
      };
    case 'productivity-chat/connected-app':
      return {
        capabilities: { display: true, gpu: true, audioPlayback: true, desktopPortals: true, clipboard: true },
        network: openNetwork(),
        filesystem: baseFilesystem([...folders, '~/Downloads'], true),
      };
    case 'productivity-chat/calls-ready':
      return {
        capabilities: {
          display: true,
          gpu: true,
          audioPlayback: true,
          audioCapture: true,
          videoCapture: true,
          desktopPortals: true,
          clipboard: true,
        },
        network: openNetwork(),
        filesystem: baseFilesystem([...folders, '~/Downloads'], true),
      };
    case 'system-utility/read-only-inspector':
      return {
        capabilities: { display: true, gpu: true, desktopPortals: true },
        network: offlineNetwork(),
        filesystem: baseFilesystem([], false),
      };
    case 'system-utility/local-utility':
      return {
        capabilities: { display: true, gpu: true, desktopPortals: true, clipboard: true },
        network: offlineNetwork(),
        filesystem: baseFilesystem(folders, true),
      };
    case 'desktop-utility/offline-app':
      return {
        capabilities: { display: true, gpu: true, desktopPortals: true, clipboard: true },
        network: offlineNetwork(),
        filesystem: baseFilesystem([], false),
      };
    case 'desktop-utility/connected-app':
      return {
        capabilities: { display: true, gpu: true, desktopPortals: true, clipboard: true },
        network: openNetwork(),
        filesystem: baseFilesystem(folders, true),
      };
    case 'cli-tool/offline-readonly':
      return { capabilities: { pty: true }, network: offlineNetwork(), filesystem: baseFilesystem([], false) };
    case 'cli-tool/offline-readwrite':
      return { capabilities: { pty: true }, network: offlineNetwork(), filesystem: baseFilesystem(folders, true) };
    case 'cli-tool/connected-tool':
      return { capabilities: { pty: true }, network: openNetwork(), filesystem: baseFilesystem(folders, true) };
    case 'background-service/localhost-only':
      return {
        capabilities: {},
        network: allowlistNetwork(['localhost', '127.0.0.1'], true),
        filesystem: baseFilesystem(folders, true),
      };
    case 'background-service/api-connected':
      return {
        capabilities: {},
        network: openNetwork(),
        filesystem: baseFilesystem(folders, true),
      };
    default:
      throw new Error(`Unknown preset '${presetId}' for category '${category}'`);
  }
}

function pushUnique(list: string[], value: string): void {
  const trimmed = value.trim();
  if (trimmed && !list.includes(trimmed)) list.push(trimmed);
}

export function applyDeltas(cfg: RuntimeConfig, defaults: CatalogEntry['defaults']): void {
  if (!defaults) return;
  for (const path of defaults.extra_allow_write ?? []) pushUnique(cfg.filesystem.allowWrite, path);
  for (const path of defaults.own_data_dirs ?? []) pushUnique(cfg.filesystem.allowWrite, path);
  for (const domain of defaults.extra_allowed_domains ?? []) pushUnique(cfg.network.allowedDomains, domain);
  if (defaults.extra_capabilities) {
    cfg.capabilities ??= {};
    for (const [key, enabled] of Object.entries(defaults.extra_capabilities)) {
      if (enabled) cfg.capabilities[key] = true;
    }
  }
}

export function resolveEntryConfigs(entry: CatalogEntry): {
  configs: Array<{ presetId: string; config: unknown }>;
  errors: string[];
} {
  const configs: Array<{ presetId: string; config: unknown }> = [];
  const errors: string[] = [];
  for (const presetId of PRESET_IDS[entry.category]) {
    const cfg = buildPresetConfig(entry.category, presetId, entry.app_type, entry.defaults?.working_dir ?? null);
    applyDeltas(cfg, entry.defaults);
    const parsed = SandboxRuntimeConfigSchema.safeParse(cfg);
    if (parsed.success) {
      configs.push({ presetId, config: parsed.data });
    } else {
      errors.push(`${entry.id}/${presetId}: ${parsed.error.issues.map((i) => `${i.path.join('.')}: ${i.message}`).join('; ')}`);
    }
  }
  return { configs, errors };
}

export function compileRows(entries: CatalogEntry[]): {
  apps: Array<{ id: string; name: string; category: string; app_type: string; tier: string; payload_json: string }>;
  matchers: Array<{ kind: string; value: string; app_id: string }>;
} {
  const apps = entries.map((entry) => ({
    id: entry.id,
    name: entry.name,
    category: entry.category,
    app_type: entry.app_type,
    tier: entry.tier,
    payload_json: JSON.stringify({
      defaults: entry.defaults ?? { extra_allow_write: [], extra_allowed_domains: [], own_data_dirs: [] },
      presets: entry.presets ?? {},
    }),
  }));
  const matchers: Array<{ kind: string; value: string; app_id: string }> = [];
  for (const entry of entries) {
    for (const [kind, values] of [
      ['desktop_id', entry.match.desktop_ids],
      ['flatpak_id', entry.match.flatpak_ids],
      ['bundle_id', entry.match.bundle_ids],
      ['binary', entry.match.binaries],
    ] as Array<[MatcherKind, string[]]>) {
      for (const value of values) {
        matchers.push({ kind, value: normalizeMatcher(kind, value), app_id: entry.id });
      }
    }
  }
  return { apps, matchers };
}

const SCHEMA_SQL = `
DROP TABLE IF EXISTS apps;
CREATE TABLE apps (
  id TEXT PRIMARY KEY,
  name TEXT NOT NULL,
  category TEXT NOT NULL,
  app_type TEXT NOT NULL,
  tier TEXT NOT NULL,
  payload_json TEXT NOT NULL
);
DROP TABLE IF EXISTS matchers;
CREATE TABLE matchers (
  kind TEXT NOT NULL,
  value TEXT NOT NULL,
  app_id TEXT NOT NULL REFERENCES apps(id),
  PRIMARY KEY (kind, value)
);
`;

export function writeCatalogDb(entries: CatalogEntry[], dbPath: string): void {
  const db = new Database(dbPath);
  try {
    db.exec(SCHEMA_SQL);
    const insertApp = db.prepare(
      'INSERT INTO apps (id, name, category, app_type, tier, payload_json) VALUES (?, ?, ?, ?, ?, ?)',
    );
    const insertMatcher = db.prepare('INSERT INTO matchers (kind, value, app_id) VALUES (?, ?, ?)');
    const { apps, matchers } = compileRows(entries);
    const insertAll = db.transaction(() => {
      for (const app of apps) {
        insertApp.run(app.id, app.name, app.category, app.app_type, app.tier, app.payload_json);
      }
      for (const matcher of matchers) {
        insertMatcher.run(matcher.kind, matcher.value, matcher.app_id);
      }
    });
    insertAll();
  } finally {
    db.close();
  }
}

export async function loadCatalogEntries(catalogDir: string): Promise<unknown[]> {
  const appsDir = join(catalogDir, 'apps');
  const entries: unknown[] = [];
  let letters: string[];
  try {
    letters = await readdir(appsDir);
  } catch {
    return entries;
  }
  letters.sort();
  for (const letter of letters) {
    const letterDir = join(appsDir, letter);
    let files: string[];
    try {
      files = await readdir(letterDir);
    } catch {
      continue;
    }
    for (const file of files.sort()) {
      if (!file.endsWith('.toml')) continue;
      const module = await import(pathToFileURL(join(letterDir, file)).href, { with: { type: 'toml' } });
      entries.push((module as { default: unknown }).default);
    }
  }
  return entries;
}

async function main(): Promise<void> {
  const validateOnly = process.argv.includes('--validate-only');
  const repoRoot = resolve(dirname(fileURLToPath(import.meta.url)), '..');
  const rawEntries = await loadCatalogEntries(join(repoRoot, 'catalog'));
  if (rawEntries.length === 0) {
    console.error('✗ no catalog entries found under catalog/apps/');
    process.exit(1);
  }

  const errors: string[] = [];
  const valid: CatalogEntry[] = [];
  rawEntries.forEach((raw, index) => {
    const entryErrors = validateEntry(raw);
    if (entryErrors.length > 0) {
      errors.push(...entryErrors.map((e) => `entry #${index}: ${e}`));
      return;
    }
    // Re-parse so zod defaults (empty match lists) are applied before collision checks.
    const parsed = entrySchema.safeParse(raw);
    if (parsed.success) valid.push(parsed.data);
  });

  errors.push(...checkCollisions(valid));

  let configCount = 0;
  for (const entry of valid) {
    const { errors: cfgErrors } = resolveEntryConfigs(entry);
    errors.push(...cfgErrors);
    configCount += PRESET_IDS[entry.category].length;
  }

  if (errors.length > 0) {
    for (const error of errors) console.error(`✗ ${error}`);
    console.error(`\n${errors.length} catalog validation error(s)`);
    process.exit(1);
  }

  console.log(`✓ ${valid.length} catalog entries, ${configCount} resolved configs valid`);
  if (validateOnly) return;

  const dbPath = join(repoRoot, 'src-tauri', 'resources', 'catalog.db');
  await mkdir(dirname(dbPath), { recursive: true });
  writeCatalogDb(valid, dbPath);
  console.log(`✓ wrote ${dbPath}`);
}

if (import.meta.main) {
  main().catch((err) => {
    console.error(err);
    process.exit(1);
  });
}