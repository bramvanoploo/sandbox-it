export interface DiscoveredApp {
  id: string;
  name: string;
  command: string;
  args: string[];
  icon?: string | null;
  terminal: boolean;
  desktopFile: string;
  categories: string[];
  comment?: string | null;
}
