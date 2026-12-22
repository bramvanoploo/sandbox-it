<script lang="ts">
  import { onMount } from 'svelte';
  import { ExternalLink, Scale } from '@lucide/svelte';
  import BrandLogo from '$lib/components/BrandLogo.svelte';
  import { isTauri } from '@tauri-apps/api/core';
  import { getVersion } from '@tauri-apps/api/app';
  import { openUrl } from '@tauri-apps/plugin-opener';
  import Badge from '$lib/components/ui/badge/Badge.svelte';
  import Button from '$lib/components/ui/button/Button.svelte';
  import Card from '$lib/components/ui/card/Card.svelte';

  const REPO_URL = 'https://github.com/bramvanoploo/sandbox-it';
  const ISSUES_URL = `${REPO_URL}/issues`;
  const LICENSE_URL = `${REPO_URL}/blob/main/LICENSE`;

  interface DependencyItem {
    name: string;
    role: string;
    url: string;
  }

  const DEPENDENCIES: ReadonlyArray<DependencyItem> = [
    {
      name: '@bramvanoploo/sandbox-runtime',
      role: 'OS sandbox engine (bubblewrap + seccomp / Seatbelt)',
      url: 'https://github.com/bramvanoploo/sandbox-runtime',
    },
    {
      name: 'Tauri v2',
      role: 'Cross-platform desktop shell & IPC',
      url: 'https://v2.tauri.app',
    },
    {
      name: 'Rust',
      role: 'Native backend, session manager & system tray',
      url: 'https://www.rust-lang.org',
    },
    {
      name: 'Svelte 5',
      role: 'Reactive frontend UI framework',
      url: 'https://svelte.dev',
    },
    {
      name: 'Tailwind CSS',
      role: 'Utility-first styling',
      url: 'https://tailwindcss.com',
    },
    {
      name: 'Bits UI',
      role: 'Accessible headless UI primitives',
      url: 'https://bits-ui.com',
    },
    {
      name: 'Lucide',
      role: 'Icon library',
      url: 'https://lucide.dev',
    },
    {
      name: 'SQLite (rusqlite)',
      role: 'Embedded app catalog database',
      url: 'https://www.sqlite.org',
    },
    {
      name: 'Bubblewrap',
      role: 'Unprivileged Linux container sandboxing',
      url: 'https://github.com/containers/bubblewrap',
    },
  ];

  interface UsageSection {
    id: string;
    title: string;
    paragraphs: string[];
    bullets?: { label: string; text: string }[];
    footer?: string;
  }

  const USAGE_SECTIONS: ReadonlyArray<UsageSection> = [
    {
      id: 'first-run',
      title: 'First run',
      paragraphs: [
        'Sandbox-It opens with your configured app list. Add your first application with Add (top-left) — the wizard recognizes most known apps from the built-in catalog and only asks what it cannot infer.',
      ],
    },
    {
      id: 'adding-an-app',
      title: 'Adding an app',
      paragraphs: ['The wizard adapts to what it knows about your application:'],
      bullets: [
        {
          label: 'Catalog hit',
          text: 'Application → Protection, with a "Recognized as … · Change category" banner.',
        },
        {
          label: 'Catalog miss',
          text: 'Application → Category → Protection, using a confidence heuristic for the category.',
        },
        {
          label: 'AI agent apps',
          text: 'Adds a trailing Inference step; vendor-locked agents (Cursor, Copilot, Gemini, Antigravity, Kiro) skip it.',
        },
      ],
      footer:
        'Pick the target command (autocomplete searches installed apps and your PATH), a working directory, and a preset (strict / balanced / open). Fine-tune any permission afterwards and save it as a custom preset (category or global). On macOS, apps that Apple blocks under a sandbox appear disabled at the bottom of the list with the reason on hover.',
    },
    {
      id: 'inference-servers',
      title: 'Inference servers',
      paragraphs: [
        'AI agent profiles include an Inference step in the wizard (and the Inference Servers card on the Network tab). Pick from known servers — Ollama, LM Studio, llama.cpp, vLLM, SGLang, Jan, GPT4All, Strata — or enter a custom host and port.',
        'Each endpoint is probed and, if unreachable, Sandbox-It scans common loopback ports and hints when a server is installed but stopped. Selected endpoints receive allow rules for localhost, 127.0.0.1, and [::1] on their port only. On WSL2, a server on the Windows host requires that host IP unless networking is mirrored.',
      ],
    },
    {
      id: 'per-app-tabs',
      title: 'Per-app tabs',
      paragraphs: ['Every configured app has eight tabs for inspecting and adjusting its sandbox:'],
      bullets: [
        {
          label: 'Overview',
          text: 'Summary of current grants, protection-level presets, and custom presets (save, apply, promote, demote, delete).',
        },
        {
          label: 'Files & folders',
          text: 'Allow/deny paths for reading and writing; all lists accept typed entries.',
        },
        {
          label: 'Network',
          text: 'Allowed/denied domains and wildcards, host:port, IPv4/IPv6 rules, and ports. Open internet is explicit opt-in. AI agent profiles show Inference Servers here; macOS expert mode adds allowMachLookup.',
        },
        {
          label: 'Hardware & devices',
          text: 'Display, GPU, audio, camera, clipboard, and PTY capabilities, plus macOS Seatbelt options.',
        },
        {
          label: 'Credentials',
          text: 'Hide sensitive files and environment variables (deny or mask). On macOS, file masking degrades to deny.',
        },
        {
          label: 'Prompts',
          text: 'Runtime permission prompts for network and filesystem access, per-item mute, and "always allow" lists.',
        },
        {
          label: 'Activity',
          text: 'Live log of blocked and allowed events with one-click allow/deny for blocked domains (hot-swapped into running sessions).',
        },
        {
          label: 'Launch',
          text: 'Working directory, extra command parameters/arguments, and native launcher install/remove.',
        },
      ],
      footer:
        'Each profile also has an Expert mode switch (default off) that reveals advanced UI controls such as git-config access, device nodes, local binding, unauthenticated proxy, and Unix sockets.',
    },
    {
      id: 'launching',
      title: 'Launching',
      paragraphs: ['You can launch sandboxed apps directly from Sandbox-It or from your desktop environment:'],
      bullets: [
        {
          label: 'From the GUI',
          text: 'Starts a monitored session; live status (Protected / Unprotected · PID) appears in the header and sidebar.',
        },
        {
          label: 'Native launchers',
          text: 'Install a .desktop entry (Linux/WSL2) or wrapper .app bundle (macOS) to launch via the headless sidecar directly. On macOS, TUI/CLI wrappers open in Terminal (override with SANDBOX_IT_TERMINAL).',
        },
        {
          label: 'Single-instance guard',
          text: 'If the app is already running outside the sandbox, Sandbox-It offers to stop it and start the sandboxed copy. Headless launchers enforce the same rule.',
        },
        {
          label: 'Declared backends',
          text: 'Backends declared on Overview → Backends launch inside the same sandbox as the app at start time.',
        },
        {
          label: 'Live monitoring',
          text: 'GUI-launched sessions stream violation and allow events in real time so you can tighten rules as you test.',
        },
      ],
    },
    {
      id: 'tray-and-windows',
      title: 'Tray & windows',
      paragraphs: [
        'The system tray lists active sessions and jumps straight to them (with optional per-app tray icons). Settings control start-on-login (XDG autostart on Linux, LaunchAgent on macOS), start-hidden, close-to-tray (destroys the WebView to save memory/CPU while keeping sandboxed apps running), UI scale, background mode, and theme.',
      ],
    },
    {
      id: 'diagnostics',
      title: 'Diagnostics',
      paragraphs: [
        'System & Diagnostics runs the sidecar\'s --check-env check and reports platform details and remediation hints across Linux (bwrap, socat, restricted user namespaces on Ubuntu 24.04+ AppArmor, audio socket caveats, WSL detection) and macOS (Seatbelt environment and capability warnings).',
      ],
    },
  ];

  // Browser dev has no Tauri version source; the shipped app always reports one.
  let version = $state('dev');
  let activeSection = $state<string>(USAGE_SECTIONS[0].id);
  let usageScrollEl = $state<HTMLDivElement | null>(null);

  function openExternal(url: string) {
    if (isTauri()) {
      void openUrl(url).catch(console.warn);
      return;
    }
    window.open(url, '_blank', 'noopener,noreferrer');
  }

  function jumpToSection(id: string) {
    activeSection = id;
    if (!usageScrollEl) return;
    const target = usageScrollEl.querySelector<HTMLElement>(`[data-usage-section="${id}"]`);
    if (!target) return;
    usageScrollEl.scrollTo({
      top: Math.max(0, target.offsetTop - usageScrollEl.offsetTop - 8),
      behavior: 'smooth',
    });
  }

  function handleUsageScroll() {
    if (!usageScrollEl) return;
    const scrollTop = usageScrollEl.scrollTop + 24;
    const containerTop = usageScrollEl.offsetTop;
    let current = USAGE_SECTIONS[0].id;
    for (const sec of USAGE_SECTIONS) {
      const el = usageScrollEl.querySelector<HTMLElement>(`[data-usage-section="${sec.id}"]`);
      if (el && el.offsetTop - containerTop <= scrollTop) {
        current = sec.id;
      }
    }
    activeSection = current;
  }

  onMount(async () => {
    if (!isTauri()) return;
    try {
      version = await getVersion();
    } catch {
      // Keep the dev fallback
    }
  });
</script>

<div class="max-w-3xl mx-auto space-y-4">
  <!-- Application Overview & License -->
  <Card class="p-6 space-y-4">
    <div class="flex items-center gap-3">
      <div
        class="size-12 rounded-xl bg-primary/10 flex items-center justify-center shrink-0"
      >
        <BrandLogo variant="mark" size={34} />
      </div>
      <div class="min-w-0">
        <div class="flex items-center gap-2 flex-wrap">
          <h3 class="text-base font-semibold truncate">Sandbox-It</h3>
          <Badge variant="outline">GPL-2.0</Badge>
        </div>
        <p class="text-xs text-muted-foreground mt-0.5">Version {version}</p>
      </div>
    </div>

    <p class="text-xs text-muted-foreground leading-relaxed">
      Least-privilege sandboxing for GUI, TUI, and CLI applications on Linux, WSL2, and macOS.
      Choose the folders, network rules, hardware capabilities, and credentials each app may use —
      everything else is blocked by the OS kernel via
      <button
        type="button"
        onclick={() => openExternal('https://github.com/bramvanoploo/sandbox-runtime')}
        class="text-foreground underline decoration-border underline-offset-2 hover:decoration-primary cursor-pointer"
      >@bramvanoploo/sandbox-runtime</button>
      (bubblewrap + seccomp on Linux, Seatbelt/<code class="font-mono text-[11px]">sandbox-exec</code> on macOS).
    </p>

    <div class="grid grid-cols-1 sm:grid-cols-2 gap-3 pt-1 text-xs">
      <div class="rounded-md border border-border bg-muted/40 px-3 py-2">
        <p class="text-[11px] text-muted-foreground">Author</p>
        <p class="font-medium mt-0.5">Bram van Oploo</p>
      </div>
      <div class="rounded-md border border-border bg-muted/40 px-3 py-2">
        <p class="text-[11px] text-muted-foreground">License</p>
        <p class="font-medium mt-0.5">GNU General Public License v2.0 (GPL-2.0)</p>
      </div>
    </div>

    <div class="flex flex-wrap items-center gap-2 pt-1">
      <Button variant="outline" size="sm" onclick={() => openExternal(REPO_URL)}>
        <ExternalLink class="size-3.5" />
        GitHub
      </Button>
      <Button variant="outline" size="sm" onclick={() => openExternal(ISSUES_URL)}>
        <ExternalLink class="size-3.5" />
        Report an issue
      </Button>
      <Button variant="outline" size="sm" onclick={() => openExternal(LICENSE_URL)}>
        <Scale class="size-3.5" />
        License
      </Button>
    </div>
  </Card>

  <!-- Usage Instructions -->
  <Card class="p-6 space-y-3">
    <div>
      <h3 class="text-sm font-semibold">Usage instructions</h3>
      <p class="text-xs text-muted-foreground mt-0.5">
        Quick reference for adding, configuring, launching, and troubleshooting sandboxed apps.
      </p>
    </div>

    <div class="grid grid-cols-1 md:grid-cols-[176px_1fr] gap-4">
      <nav
        aria-label="Usage instructions index"
        class="flex md:flex-col gap-1 overflow-x-auto md:overflow-visible no-scrollbar"
      >
        {#each USAGE_SECTIONS as section (section.id)}
          <button
            type="button"
            onclick={() => jumpToSection(section.id)}
            class="text-left text-xs whitespace-nowrap rounded-md px-2.5 py-1.5 transition-colors cursor-pointer {activeSection ===
            section.id
              ? 'bg-primary/12 text-foreground font-medium'
              : 'text-muted-foreground hover:bg-accent/60 hover:text-foreground'}"
          >
            {section.title}
          </button>
        {/each}
      </nav>

      <div
        bind:this={usageScrollEl}
        onscroll={handleUsageScroll}
        class="max-h-[420px] overflow-y-auto space-y-5 rounded-md border border-border bg-muted/30 p-4"
      >
        {#each USAGE_SECTIONS as section (section.id)}
          <section data-usage-section={section.id} class="space-y-2 scroll-mt-2">
            <h4 class="text-xs font-semibold text-foreground">{section.title}</h4>
            {#each section.paragraphs as paragraph}
              <p class="text-xs text-muted-foreground leading-relaxed">{paragraph}</p>
            {/each}
            {#if section.bullets}
              <ul class="space-y-1.5 text-xs text-muted-foreground leading-relaxed list-disc pl-4">
                {#each section.bullets as item (item.label)}
                  <li>
                    <span class="font-medium text-foreground">{item.label}</span> — {item.text}
                  </li>
                {/each}
              </ul>
            {/if}
            {#if section.footer}
              <p class="text-xs text-muted-foreground leading-relaxed">{section.footer}</p>
            {/if}
          </section>
        {/each}
      </div>
    </div>
  </Card>

  <!-- Dependencies & Frameworks -->
  <Card class="p-6 space-y-3">
    <div>
      <h3 class="text-sm font-semibold">Built with</h3>
      <p class="text-xs text-muted-foreground mt-0.5">
        Core engines, frameworks, and libraries powering Sandbox-It.
      </p>
    </div>

    <div class="grid grid-cols-1 sm:grid-cols-2 gap-2">
      {#each DEPENDENCIES as dep (dep.name)}
        <button
          type="button"
          onclick={() => openExternal(dep.url)}
          class="group text-left rounded-md border border-border bg-muted/40 hover:bg-accent/60 transition-colors px-3 py-2 cursor-pointer"
        >
          <div class="flex items-center justify-between gap-2">
            <span class="text-xs font-medium text-foreground truncate">{dep.name}</span>
            <ExternalLink
              class="size-3 shrink-0 text-muted-foreground group-hover:text-foreground transition-colors"
            />
          </div>
          <p class="text-[11px] text-muted-foreground mt-0.5">{dep.role}</p>
        </button>
      {/each}
    </div>
  </Card>
</div>
