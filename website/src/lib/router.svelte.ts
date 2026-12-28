import { i18n } from './i18n/index.svelte';

export type RouteId = 'home' | 'walkthrough' | 'features' | 'download';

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
    document.title = i18n.messages.meta.titles[this.current];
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
