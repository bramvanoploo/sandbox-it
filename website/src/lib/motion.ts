// Lightweight, GPU-composited scroll reveal and parallax Svelte actions.
// Both automatically turn into no-ops when prefers-reduced-motion: reduce is active.

function prefersReducedMotion(): boolean {
  return (
    typeof window !== 'undefined' &&
    typeof window.matchMedia === 'function' &&
    window.matchMedia('(prefers-reduced-motion: reduce)').matches
  );
}

export function reveal(node: HTMLElement, opts?: { delay?: number }) {
  const delay = opts?.delay ?? 0;
  if (prefersReducedMotion() || typeof IntersectionObserver === 'undefined') {
    node.classList.add('reveal-visible');
    return {};
  }

  // Never hide elements already inside or above the current viewport.
  const rect = node.getBoundingClientRect();
  if (rect.top < (window.innerHeight || 800) + 40) {
    node.classList.add('reveal-visible');
    return {};
  }

  node.classList.add('reveal-item');
  if (delay > 0) {
    node.style.transitionDelay = `${delay}ms`;
  }

  const show = () => {
    node.classList.add('reveal-visible');
    observer.unobserve(node);
    window.removeEventListener('scroll', checkScroll);
  };

  const observer = new IntersectionObserver(
    (entries) => {
      for (const entry of entries) {
        if (entry.isIntersecting || entry.boundingClientRect.top < (window.innerHeight || 800)) {
          show();
          break;
        }
      }
    },
    { threshold: 0.01, rootMargin: '0px 0px 60px 0px' },
  );

  // Fallback for fast jumps / programmatic scrolling that skip intermediate observer ticks.
  const checkScroll = () => {
    if (node.getBoundingClientRect().top < (window.innerHeight || 800) + 60) {
      show();
    }
  };

  observer.observe(node);
  window.addEventListener('scroll', checkScroll, { passive: true });

  return {
    destroy() {
      observer.disconnect();
      window.removeEventListener('scroll', checkScroll);
    },
  };
}

interface ParallaxItem {
  node: HTMLElement;
  speed: number;
  maxOffset: number;
}

const parallaxItems = new Set<ParallaxItem>();
let rafId = 0;
let listenersAttached = false;

function updateParallax(): void {
  rafId = 0;
  if (typeof window === 'undefined') return;
  const disabled = prefersReducedMotion() || window.innerWidth < 768;
  const vh = window.innerHeight || 1;

  for (const item of parallaxItems) {
    if (disabled) {
      item.node.style.transform = '';
      continue;
    }
    const rect = item.node.getBoundingClientRect();
    const centerDelta = rect.top + rect.height * 0.5 - vh * 0.5;
    const raw = -centerDelta * item.speed;
    const offset = Math.max(-item.maxOffset, Math.min(item.maxOffset, raw));
    item.node.style.transform = `translate3d(0, ${offset.toFixed(2)}px, 0)`;
  }
}

function scheduleParallax(): void {
  if (!rafId && typeof requestAnimationFrame === 'function') {
    rafId = requestAnimationFrame(updateParallax);
  }
}

function ensureParallaxListeners(): void {
  if (listenersAttached || typeof window === 'undefined') return;
  listenersAttached = true;
  window.addEventListener('scroll', scheduleParallax, { passive: true });
  window.addEventListener('resize', scheduleParallax, { passive: true });
}

function maybeDetachParallaxListeners(): void {
  if (!listenersAttached || parallaxItems.size > 0 || typeof window === 'undefined') return;
  listenersAttached = false;
  window.removeEventListener('scroll', scheduleParallax);
  window.removeEventListener('resize', scheduleParallax);
  if (rafId) {
    cancelAnimationFrame(rafId);
    rafId = 0;
  }
}

export function parallax(
  node: HTMLElement,
  opts?: { speed?: number; maxOffset?: number },
) {
  const item: ParallaxItem = {
    node,
    speed: opts?.speed ?? 0.06,
    maxOffset: opts?.maxOffset ?? 28,
  };

  node.style.willChange = 'transform';
  parallaxItems.add(item);
  ensureParallaxListeners();
  scheduleParallax();

  return {
    update(nextOpts?: { speed?: number; maxOffset?: number }) {
      item.speed = nextOpts?.speed ?? 0.06;
      item.maxOffset = nextOpts?.maxOffset ?? 28;
      scheduleParallax();
    },
    destroy() {
      parallaxItems.delete(item);
      node.style.transform = '';
      node.style.willChange = '';
      maybeDetachParallaxListeners();
    },
  };
}
