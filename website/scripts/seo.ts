export const SITE_URL = 'https://sandbox-it.sudo.systems';
export const OG_IMAGE_URL = `${SITE_URL}/og-image.png`;
export const HERO_SCREENSHOT_URL = `${SITE_URL}/screenshots/dark/hero-overview.png`;
export const REPO_URL = 'https://github.com/bramvanoploo/sandbox-it';
export const LICENSE_URL = 'https://www.gnu.org/licenses/old-licenses/gpl-2.0.html';

export const ISO_LOCALES: readonly string[] = [
  'en',
  'zh',
  'hi',
  'es',
  'ar',
  'fr',
  'bn',
  'pt',
  'nl',
  'sv',
  'fi',
  'it',
  'de',
  'ja',
];

export const OG_LOCALES: readonly string[] = [
  'en_US',
  'zh_CN',
  'hi_IN',
  'es_ES',
  'ar_AR',
  'fr_FR',
  'bn_BD',
  'pt_BR',
  'nl_NL',
  'sv_SE',
  'fi_FI',
  'it_IT',
  'de_DE',
  'ja_JP',
];

export type SeoRouteId = 'home' | 'walkthrough' | 'features' | 'download';

export interface RouteSeoConfig {
  id: SeoRouteId;
  path: string;
  title: string;
  description: string;
  ogType: 'website';
  priority: string;
  changefreq: 'weekly' | 'monthly';
  breadcrumbName?: string;
}

export const ROUTE_SEO: Record<SeoRouteId, RouteSeoConfig> = {
  home: {
    id: 'home',
    path: '/',
    title: 'Sandbox-It — Simple App & AI Agent Sandboxing',
    description:
      'One-click least-privilege sandboxing for desktop apps and AI agents on Linux, WSL2, and macOS. Powered by bubblewrap, seccomp, and Seatbelt.',
    ogType: 'website',
    priority: '1.0',
    changefreq: 'weekly',
  },
  walkthrough: {
    id: 'walkthrough',
    path: '/walkthrough',
    title: 'Guided Walkthrough — Sandbox-It',
    description:
      'Step-by-step visual tour of Sandbox-It: ~21,500-app catalog, AI server picker, presets, 7 configuration tabs, live activity review, and native launchers.',
    ogType: 'website',
    priority: '0.9',
    changefreq: 'monthly',
    breadcrumbName: 'Walkthrough',
  },
  features: {
    id: 'features',
    path: '/features',
    title: 'Safety & Features — Sandbox-It',
    description:
      'See how Sandbox-It protects credentials, files, network, and hardware with honest early-development limits across Linux, WSL2, and macOS.',
    ogType: 'website',
    priority: '0.8',
    changefreq: 'monthly',
    breadcrumbName: 'Features',
  },
  download: {
    id: 'download',
    path: '/download',
    title: 'Download — Sandbox-It',
    description:
      'Download free, open-source Sandbox-It (GPL-2.0) for Linux (AppImage, .deb, .rpm), WSL2/WSLg, and macOS (Universal .dmg) directly from GitHub Releases.',
    ogType: 'website',
    priority: '0.9',
    changefreq: 'weekly',
    breadcrumbName: 'Download',
  },
};

function escapeAttr(value: string): string {
  return value
    .replace(/&/g, '&amp;')
    .replace(/"/g, '&quot;')
    .replace(/</g, '&lt;')
    .replace(/>/g, '&gt;');
}

function escapeHtml(value: string): string {
  return value.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;');
}

export function canonicalUrl(route: SeoRouteId): string {
  const path = ROUTE_SEO[route].path;
  return path === '/' ? `${SITE_URL}/` : `${SITE_URL}${path}`;
}

export function buildJsonLd(route: SeoRouteId, version: string, releaseUrl: string): string {
  const graph: Array<Record<string, unknown>> = [
    {
      '@type': 'WebSite',
      '@id': `${SITE_URL}/#website`,
      name: 'Sandbox-It',
      url: `${SITE_URL}/`,
      inLanguage: ISO_LOCALES,
    },
    {
      '@type': 'SoftwareApplication',
      '@id': `${SITE_URL}/#software`,
      name: 'Sandbox-It',
      description: ROUTE_SEO.home.description,
      applicationCategory: 'SecurityApplication',
      operatingSystem: 'Linux, WSL2, macOS',
      softwareVersion: version,
      url: `${SITE_URL}/`,
      downloadUrl: `${SITE_URL}/download`,
      releaseNotes: releaseUrl,
      license: LICENSE_URL,
      isAccessibleForFree: true,
      offers: {
        '@type': 'Offer',
        price: '0',
        priceCurrency: 'USD',
      },
      image: OG_IMAGE_URL,
      screenshot: HERO_SCREENSHOT_URL,
      codeRepository: REPO_URL,
    },
  ];

  const cfg = ROUTE_SEO[route];
  if (cfg.breadcrumbName) {
    graph.push({
      '@type': 'BreadcrumbList',
      itemListElement: [
        {
          '@type': 'ListItem',
          position: 1,
          name: 'Home',
          item: `${SITE_URL}/`,
        },
        {
          '@type': 'ListItem',
          position: 2,
          name: cfg.breadcrumbName,
          item: canonicalUrl(route),
        },
      ],
    });
  }

  return JSON.stringify({
    '@context': 'https://schema.org',
    '@graph': graph,
  });
}

export function buildSeoHeadTags(
  route: SeoRouteId,
  version: string,
  releaseUrl: string,
  opts?: { noindex?: boolean },
): string {
  const cfg = ROUTE_SEO[route];
  const url = canonicalUrl(route);
  const title = opts?.noindex ? 'Page Not Found — Sandbox-It' : cfg.title;
  const robots = opts?.noindex ? 'noindex, follow' : 'index, follow, max-image-preview:large';
  const imageAlt =
    'Sandbox-It desktop application protecting Claude Code inside a least-privilege sandbox on dark theme';

  const alternateOgLocales = OG_LOCALES.filter((l) => l !== 'en_US')
    .map((l) => `    <meta property="og:locale:alternate" content="${l}" />`)
    .join('\n');

  const lines = [
    `    <meta name="description" content="${escapeAttr(cfg.description)}" />`,
    `    <meta name="robots" content="${robots}" />`,
    `    <meta name="keywords" content="Sandbox-It, app sandboxing, AI agent security, bubblewrap, seccomp, macOS Seatbelt, least privilege, Linux, WSL2, macOS, open source" />`,
    `    <link rel="canonical" href="${escapeAttr(url)}" />`,
    `    <meta property="og:site_name" content="Sandbox-It" />`,
    `    <meta property="og:type" content="${cfg.ogType}" />`,
    `    <meta property="og:title" content="${escapeAttr(title)}" />`,
    `    <meta property="og:description" content="${escapeAttr(cfg.description)}" />`,
    `    <meta property="og:url" content="${escapeAttr(url)}" />`,
    `    <meta property="og:image" content="${escapeAttr(OG_IMAGE_URL)}" />`,
    `    <meta property="og:image:type" content="image/png" />`,
    `    <meta property="og:image:width" content="1200" />`,
    `    <meta property="og:image:height" content="630" />`,
    `    <meta property="og:image:alt" content="${escapeAttr(imageAlt)}" />`,
    `    <meta property="og:locale" content="en_US" />`,
    alternateOgLocales,
    `    <meta name="twitter:card" content="summary_large_image" />`,
    `    <meta name="twitter:title" content="${escapeAttr(title)}" />`,
    `    <meta name="twitter:description" content="${escapeAttr(cfg.description)}" />`,
    `    <meta name="twitter:image" content="${escapeAttr(OG_IMAGE_URL)}" />`,
    `    <meta name="twitter:image:alt" content="${escapeAttr(imageAlt)}" />`,
    `    <script type="application/ld+json">${buildJsonLd(route, version, releaseUrl)}</script>`,
  ];

  return lines.join('\n');
}

export function applyRouteSeoToHtml(
  html: string,
  route: SeoRouteId,
  version: string,
  releaseUrl: string,
  opts?: { noindex?: boolean },
): string {
  const title = opts?.noindex ? 'Page Not Found — Sandbox-It' : ROUTE_SEO[route].title;
  const seoBlock = `<!-- SEO_HEAD_START -->\n${buildSeoHeadTags(route, version, releaseUrl, opts)}\n    <!-- SEO_HEAD_END -->`;

  let out = html.replace(/<title>[\s\S]*?<\/title>/, `<title>${escapeHtml(title)}</title>`);
  if (/<!-- SEO_HEAD_START -->[\s\S]*?<!-- SEO_HEAD_END -->/.test(out)) {
    out = out.replace(/<!-- SEO_HEAD_START -->[\s\S]*?<!-- SEO_HEAD_END -->/, seoBlock);
  }
  return out;
}

export function buildSitemapXml(lastmod: string): string {
  const urls = (Object.keys(ROUTE_SEO) as SeoRouteId[])
    .map((id) => {
      const cfg = ROUTE_SEO[id];
      return [
        '  <url>',
        `    <loc>${canonicalUrl(id)}</loc>`,
        `    <lastmod>${lastmod}</lastmod>`,
        `    <changefreq>${cfg.changefreq}</changefreq>`,
        `    <priority>${cfg.priority}</priority>`,
        '  </url>',
      ].join('\n');
    })
    .join('\n');

  return `<?xml version="1.0" encoding="UTF-8"?>\n<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">\n${urls}\n</urlset>\n`;
}

export function buildRobotsTxt(): string {
  return `User-agent: *\nAllow: /\n\nSitemap: ${SITE_URL}/sitemap.xml\n`;
}
