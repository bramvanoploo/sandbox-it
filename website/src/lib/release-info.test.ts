import { describe, expect, it } from 'vitest';
import { buildReleaseInfo, normalizeVersion } from '../../scripts/release-info';

describe('release-info', () => {
  it('normalizes version strings by stripping leading v and whitespace', () => {
    expect(normalizeVersion('v0.5.0')).toBe('0.5.0');
    expect(normalizeVersion('  V1.2.3  ')).toBe('1.2.3');
    expect(normalizeVersion('0.4.2')).toBe('0.4.2');
  });

  it('builds verified fallback URLs for all Linux and macOS release assets', () => {
    const info = buildReleaseInfo('v0.5.0');
    expect(info.version).toBe('0.5.0');
    expect(info.tag).toBe('v0.5.0');
    expect(info.source).toBe('fallback');
    expect(info.releaseUrl).toBe('https://github.com/bramvanoploo/sandbox-it/releases/tag/v0.5.0');
    expect(info.assets.linuxAppImageX64).toContain('Sandbox-It_0.5.0_amd64.AppImage');
    expect(info.assets.linuxDebX64).toContain('Sandbox-It_0.5.0_amd64.deb');
    expect(info.assets.linuxDebArm64).toContain('Sandbox-It_0.5.0_arm64.deb');
    expect(info.assets.linuxRpmX64).toContain('Sandbox-It-0.5.0-1.x86_64.rpm');
    expect(info.assets.linuxRpmArm64).toContain('Sandbox-It-0.5.0-1.aarch64.rpm');
    expect(info.assets.macosUniversalDmg).toContain('Sandbox-It_0.5.0_universal.dmg');
    expect(JSON.stringify(info).toLowerCase()).not.toContain('aur');
  });

  it('prefers exact asset URLs returned by the GitHub Release API', () => {
    const apiAssets = [
      {
        name: 'Sandbox-It_0.6.0_amd64.AppImage',
        browser_download_url: 'https://example.test/custom/Sandbox-It_0.6.0_amd64.AppImage',
      },
      {
        name: 'Sandbox-It_0.6.0_amd64.deb',
        browser_download_url: 'https://example.test/custom/Sandbox-It_0.6.0_amd64.deb',
      },
      {
        name: 'Sandbox-It_0.6.0_arm64.deb',
        browser_download_url: 'https://example.test/custom/Sandbox-It_0.6.0_arm64.deb',
      },
      {
        name: 'Sandbox-It-0.6.0-1.x86_64.rpm',
        browser_download_url: 'https://example.test/custom/Sandbox-It-0.6.0-1.x86_64.rpm',
      },
      {
        name: 'Sandbox-It-0.6.0-1.aarch64.rpm',
        browser_download_url: 'https://example.test/custom/Sandbox-It-0.6.0-1.aarch64.rpm',
      },
      {
        name: 'Sandbox-It_0.6.0_universal.dmg',
        browser_download_url: 'https://example.test/custom/Sandbox-It_0.6.0_universal.dmg',
      },
    ];

    const info = buildReleaseInfo('0.6.0', apiAssets);
    expect(info.source).toBe('github-api');
    expect(info.assets.linuxAppImageX64).toBe(apiAssets[0].browser_download_url);
    expect(info.assets.linuxDebArm64).toBe(apiAssets[2].browser_download_url);
    expect(info.assets.linuxRpmArm64).toBe(apiAssets[4].browser_download_url);
    expect(info.assets.macosUniversalDmg).toBe(apiAssets[5].browser_download_url);
  });
});
