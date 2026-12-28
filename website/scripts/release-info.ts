export interface ReleaseAssets {
  linuxAppImageX64: string;
  linuxDebX64: string;
  linuxDebArm64: string;
  linuxRpmX64: string;
  linuxRpmArm64: string;
  macosUniversalDmg: string;
}

export interface ReleaseInfo {
  version: string;
  tag: string;
  releaseUrl: string;
  assets: ReleaseAssets;
  source: 'github-api' | 'fallback';
}

export interface GitHubReleaseAsset {
  name: string;
  browser_download_url: string;
}

const REPO = 'bramvanoploo/sandbox-it';
const RELEASES_BASE = `https://github.com/${REPO}/releases`;

export function normalizeVersion(raw: string): string {
  return raw.trim().replace(/^v+/i, '');
}

function findAssetUrl(
  apiAssets: GitHubReleaseAsset[] | undefined,
  matcher: (name: string) => boolean,
  fallbackUrl: string,
): string {
  const hit = apiAssets?.find((a) => matcher(a.name));
  return hit?.browser_download_url || fallbackUrl;
}

export function buildReleaseInfo(
  rawVersion: string,
  apiAssets?: GitHubReleaseAsset[],
): ReleaseInfo {
  const version = normalizeVersion(rawVersion);
  const tag = `v${version}`;
  const dl = `${RELEASES_BASE}/download/${tag}`;

  const fallbackAssets: ReleaseAssets = {
    linuxAppImageX64: `${dl}/Sandbox-It_${version}_amd64.AppImage`,
    linuxDebX64: `${dl}/Sandbox-It_${version}_amd64.deb`,
    linuxDebArm64: `${dl}/Sandbox-It_${version}_arm64.deb`,
    linuxRpmX64: `${dl}/Sandbox-It-${version}-1.x86_64.rpm`,
    linuxRpmArm64: `${dl}/Sandbox-It-${version}-1.aarch64.rpm`,
    macosUniversalDmg: `${dl}/Sandbox-It_${version}_universal.dmg`,
  };

  const hasApiAssets = Array.isArray(apiAssets) && apiAssets.length > 0;

  return {
    version,
    tag,
    releaseUrl: `${RELEASES_BASE}/tag/${tag}`,
    source: hasApiAssets ? 'github-api' : 'fallback',
    assets: {
      linuxAppImageX64: findAssetUrl(
        apiAssets,
        (n) => /\.AppImage$/i.test(n) && /(amd64|x86_64)/i.test(n),
        fallbackAssets.linuxAppImageX64,
      ),
      linuxDebX64: findAssetUrl(
        apiAssets,
        (n) => /_amd64\.deb$/i.test(n),
        fallbackAssets.linuxDebX64,
      ),
      linuxDebArm64: findAssetUrl(
        apiAssets,
        (n) => /_arm64\.deb$/i.test(n),
        fallbackAssets.linuxDebArm64,
      ),
      linuxRpmX64: findAssetUrl(
        apiAssets,
        (n) => /x86_64\.rpm$/i.test(n),
        fallbackAssets.linuxRpmX64,
      ),
      linuxRpmArm64: findAssetUrl(
        apiAssets,
        (n) => /aarch64\.rpm$/i.test(n),
        fallbackAssets.linuxRpmArm64,
      ),
      macosUniversalDmg: findAssetUrl(
        apiAssets,
        (n) => /universal\.dmg$/i.test(n),
        fallbackAssets.macosUniversalDmg,
      ),
    },
  };
}

export async function resolveReleaseInfo(fallbackVersion: string): Promise<ReleaseInfo> {
  const override = process.env.WEBSITE_RELEASE_VERSION?.trim();
  const shouldFetch = process.env.FETCH_GITHUB_RELEASE === '1' || Boolean(override);

  if (!shouldFetch) {
    return buildReleaseInfo(fallbackVersion);
  }

  const endpoint = override
    ? `https://api.github.com/repos/${REPO}/releases/tags/v${normalizeVersion(override)}`
    : `https://api.github.com/repos/${REPO}/releases/latest`;

  const headers: Record<string, string> = {
    Accept: 'application/vnd.github+json',
    'User-Agent': 'sandbox-it-website-build',
  };
  if (process.env.GITHUB_TOKEN) {
    headers.Authorization = `Bearer ${process.env.GITHUB_TOKEN}`;
  }

  const controller = new AbortController();
  const timeout = setTimeout(() => controller.abort(), 8000);

  try {
    const res = await fetch(endpoint, { headers, signal: controller.signal });
    if (!res.ok) {
      throw new Error(`GitHub API responded with ${res.status}`);
    }
    const data = (await res.json()) as {
      tag_name?: string;
      assets?: GitHubReleaseAsset[];
    };
    const version = data.tag_name || override || fallbackVersion;
    return buildReleaseInfo(version, data.assets);
  } catch (err) {
    const reason = err instanceof Error ? err.message : String(err);
    console.warn(`[website] Falling back to local release info (${reason})`);
    return buildReleaseInfo(override || fallbackVersion);
  } finally {
    clearTimeout(timeout);
  }
}
