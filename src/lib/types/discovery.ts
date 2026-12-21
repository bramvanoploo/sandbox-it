export interface DiscoveredApp {
  id: string;
  name: string;
  command: string;
  args: string[];
  icon?: string | null;
  terminal: boolean;
  desktopFile: string;
  categories: string[];
  keywords: string[];
  mimeTypes: string[];
  comment?: string | null;
  /** True when AMFI kills the app at exec (Apple system app) — picker disables it. */
  macosLaunchBlocked: boolean;
  /** Advisory note about launch constraints, shown in the picker. */
  macosLaunchNote?: string | null;
}
