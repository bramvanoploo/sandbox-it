import { i18n } from './i18n/index.svelte';

export type RouteId = 'home' | 'walkthrough' | 'features' | 'download';

const SITE_URL = 'https://sandbox-it.sudo.systems';

const ROUTE_PATHS: Record<RouteId, string> = {
  home: '/',
  walkthrough: '/walkthrough',
  features: '/features',
  download: '/download',
};

export function parseRoute(pathname: string): RouteId {
  const clean = pathname.trim().replace(/\/+$/, '') || '/';
  if (clean === '/walkthrough') return 'walkthrough';
  if (clean === '/features') return 'features';
  if (clean === '/download') return 'download';
  return 'home';
}

export function routePath(id: RouteId): string {
  return ROUTE_PATHS[id];
}

function readCurrentRoute(): RouteId {
  if (typeof window === 'undefined') return 'home';
  return parseRoute(window.location.pathname);
}

function setMeta(selector: string, attr: string, value: string): void {
  const el = document.querySelector(selector);
  if (el) el.setAttribute(attr, value);
}

class RouterStore {
  current = $state<RouteId>(readCurrentRoute());
  private initialized = false;

  init(): void {
    if (this.initialized || typeof window === 'undefined') return;
    this.initialized = true;
    this.current = parseRoute(window.location.pathname);
    this.syncTitle();
    window.addEventListener('popstate', () => {
      this.current = parseRoute(window.location.pathname);
      this.syncTitle();
      window.scrollTo({ top: 0, behavior: 'auto' });
    });
  }

  syncTitle(): void {
    if (typeof document === 'undefined') return;
    const title = i18n.messages.meta.titles[this.current];
    const description = i18n.messages.meta.description;
    const path = routePath(this.current);
    const canonical = path === '/' ? `${SITE_URL}/` : `${SITE_URL}${path}`;

    document.title = title;
    setMeta('meta[name="description"]', 'content', description);
    setMeta('link[rel="canonical"]', 'href', canonical);
    setMeta('meta[property="og:title"]', 'content', title);
    setMeta('meta[property="og:description"]', 'content', description);
    setMeta('meta[property="og:url"]', 'content', canonical);
    setMeta('meta[name="twitter:title"]', 'content', title);
    setMeta('meta[name="twitter:description"]', 'content', description);
  }

  navigate(id: RouteId, hash?: string): void {
    const path = routePath(id);
    const fullUrl = hash ? `${path}#${hash.replace(/^#/, '')}` : path;
    const changedRoute = this.current !== id;
    this.current = id;

    if (typeof window !== 'undefined') {
      if (window.location.pathname + window.location.hash !== fullUrl) {
        window.history.pushState({}, '', fullUrl);
      }
      this.syncTitle();

      if (hash) {
        const targetId = hash.replace(/^#/, '');
        requestAnimationFrame(() => {
          document.getElementById(targetId)?.scrollIntoView({ behavior: 'smooth', block: 'start' });
        });
      } else if (changedRoute) {
        window.scrollTo({ top: 0, behavior: 'auto' });
      } else {
        window.scrollTo({ top: 0, behavior: 'smooth' });
      }
    }
  }
}

export const router = new RouterStore();
