import { describe, expect, it } from 'vitest';
import {
  applyRouteSeoToHtml,
  buildJsonLd,
  buildRobotsTxt,
  buildSitemapXml,
  ISO_LOCALES,
  SITE_URL,
} from '../../scripts/seo';

const SAMPLE_HTML = `<!doctype html>
<html lang="en">
  <head>
    <title>Placeholder</title>
    <!-- SEO_HEAD_START -->
    <!-- SEO_HEAD_END -->
  </head>
  <body></body>
</html>`;

describe('seo', () => {
  it('generates valid robots.txt pointing to the canonical sitemap', () => {
    const robots = buildRobotsTxt();
    expect(robots).toContain('User-agent: *');
    expect(robots).toContain('Allow: /');
    expect(robots).toContain(`Sitemap: ${SITE_URL}/sitemap.xml`);
  });

  it('generates sitemap.xml containing all 4 canonical routes', () => {
    const xml = buildSitemapXml('2026-12-28');
    expect(xml).toContain('<?xml version="1.0" encoding="UTF-8"?>');
    expect(xml).toContain(`<loc>${SITE_URL}/</loc>`);
    expect(xml).toContain(`<loc>${SITE_URL}/walkthrough</loc>`);
    expect(xml).toContain(`<loc>${SITE_URL}/features</loc>`);
    expect(xml).toContain(`<loc>${SITE_URL}/download</loc>`);
    expect(xml).toContain('<lastmod>2026-12-28</lastmod>');
  });

  it('builds parseable JSON-LD with free SoftwareApplication and subroute breadcrumbs', () => {
    const homeLd = JSON.parse(
      buildJsonLd('home', '0.5.0', 'https://github.com/bramvanoploo/sandbox-it/releases/tag/v0.5.0'),
    ) as { '@graph': Array<Record<string, unknown>> };

    const website = homeLd['@graph'].find((n) => n['@type'] === 'WebSite');
    const app = homeLd['@graph'].find((n) => n['@type'] === 'SoftwareApplication');
    expect(website?.inLanguage).toEqual(ISO_LOCALES);
    expect(app?.softwareVersion).toBe('0.5.0');
    expect(app?.isAccessibleForFree).toBe(true);
    expect((app?.offers as Record<string, unknown>)?.price).toBe('0');
    expect(homeLd['@graph'].some((n) => n['@type'] === 'BreadcrumbList')).toBe(false);

    const dlLd = JSON.parse(
      buildJsonLd(
        'download',
        '0.5.0',
        'https://github.com/bramvanoploo/sandbox-it/releases/tag/v0.5.0',
      ),
    ) as { '@graph': Array<Record<string, unknown>> };
    expect(dlLd['@graph'].some((n) => n['@type'] === 'BreadcrumbList')).toBe(true);
  });

  it('applies unique titles, canonicals, OG/Twitter tags per route and noindex on 404', () => {
    const rel = 'https://github.com/bramvanoploo/sandbox-it/releases/tag/v0.5.0';
    const home = applyRouteSeoToHtml(SAMPLE_HTML, 'home', '0.5.0', rel);
    const wt = applyRouteSeoToHtml(SAMPLE_HTML, 'walkthrough', '0.5.0', rel);
    const notFound = applyRouteSeoToHtml(SAMPLE_HTML, 'home', '0.5.0', rel, { noindex: true });

    expect(home).toContain(`<link rel="canonical" href="${SITE_URL}/" />`);
    expect(home).toContain('property="og:image:width" content="1200"');
    expect(home).toContain('property="og:image:height" content="630"');
    expect(home).toContain('name="twitter:card" content="summary_large_image"');
    expect(home).toContain('property="og:locale:alternate" content="nl_NL"');
    expect(home).toContain('property="og:locale:alternate" content="ja_JP"');

    expect(wt).toContain(`<link rel="canonical" href="${SITE_URL}/walkthrough" />`);
    expect(wt).toContain(`<meta property="og:url" content="${SITE_URL}/walkthrough" />`);
    expect(wt).not.toEqual(home);

    expect(notFound).toContain('<meta name="robots" content="noindex, follow" />');
    expect(notFound).toContain('<title>Page Not Found — Sandbox-It</title>');
  });
});
