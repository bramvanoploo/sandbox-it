export interface DependencyCheck {
  errors: string[];
  warnings: string[];
}

export interface LinuxHostEnvironment {
  displayServer: 'wayland' | 'x11' | 'xwayland' | 'none';
  waylandSocket?: string;
  x11Socket?: string;
  audioDaemon: 'pipewire' | 'pulseaudio' | 'alsa' | 'none';
  pipewireSocket?: string;
  pulseSocket?: string;
  dbusSessionSocket?: string;
  hasDri: boolean;
  gpuDevices: string[];
  videoDevices: string[];
  usernsRestricted?: boolean;
  wslVersion?: string;
}

export interface HostEnvironment {
  platform: 'linux' | 'macos' | string;
  linux?: LinuxHostEnvironment;
}

export interface ResolvedCapabilitiesReport {
  warnings: Array<{ code: string; message: string }>;
  envPassthrough: string[];
}

export interface CheckEnvResult {
  version: string;
  dependencies: DependencyCheck;
  hostEnvironment: HostEnvironment;
  resolvedCapabilities?: ResolvedCapabilitiesReport;
}

export interface ThemePalette {
  background: string | null;
  foreground: string | null;
  card: string | null;
  border: string | null;
  muted: string | null;
}

export interface SystemTheme {
  colorScheme: 'light' | 'dark';
  accentColor: string | null;
  source: string;
  palette: ThemePalette | null;
}

export type ThemeMode =
  | 'system-full'
  | 'system-accent'
  | 'light'
  | 'dark'
  | 'sudo-systems-dark'
  | 'sudo-systems-light';
