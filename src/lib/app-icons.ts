import {
  AppWindow,
  Film,
  Globe,
  MessageSquare,
  Music,
  Server,
  Sparkles,
  Terminal,
  Wrench,
} from '@lucide/svelte';
import type { AppCategory } from './types/profile';

export const CATEGORY_FALLBACK_ICONS: Record<AppCategory, typeof Globe> = {
  'ai-agent': Sparkles,
  'web-browser': Globe,
  'audio-production': Music,
  'video-creative': Film,
  'productivity-chat': MessageSquare,
  'system-utility': Wrench,
  'desktop-utility': AppWindow,
  'cli-tool': Terminal,
  'background-service': Server,
};

export function fallbackIconFor(category: AppCategory | null | undefined) {
  return (category && CATEGORY_FALLBACK_ICONS[category]) || AppWindow;
}

// Resolved data URLs per icon name; null = resolved miss (cached to avoid rescans).
export const resolveIconCache = new Map<string, string | null>();
