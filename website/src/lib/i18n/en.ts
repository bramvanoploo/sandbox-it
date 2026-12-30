import type { Messages } from './types';

export const en: Messages = {
  meta: {
    description:
      'Sandbox-It gives you simple, one-click control over what desktop apps and AI agents can access on Linux, WSL2, and macOS.',
    titles: {
      home: 'Sandbox-It — Simple App & AI Agent Sandboxing',
      walkthrough: 'Walkthrough — Sandbox-It',
      features: 'Safety & Features — Sandbox-It',
      download: 'Download — Sandbox-It',
    },
  },
  common: {
    skipToContent: 'Skip to main content',
    brandLabel: 'Sandbox-It home',
    zoomHint: 'Click to enlarge',
    closeLightbox: 'Close enlarged screenshot',
    openMenu: 'Open navigation menu',
    closeMenu: 'Close navigation menu',
    switchToLight: 'Switch to light theme',
    switchToDark: 'Switch to dark theme',
    languageLabel: 'Language',
    nextStepLabel: 'Next step',
    backToTop: 'Back to top',
    badgeVersion: 'v{version}',
  },
  splash: {
    ariaLabel: 'Loading Sandbox-It',
    caption: 'Loading Sandbox-It…',
    skipHint: 'Click anywhere to skip',
  },
  earlyDev: {
    badge: 'Early & active development',
    splashLabel: 'Early & active development — expect bugs and missing functionality',
    bannerText:
      'Sandbox-It is in early, active development. It will certainly contain bugs, rough edges, and missing functionality — use with care.',
  },
  nav: {
    primaryAria: 'Main navigation',
    home: 'Home',
    walkthrough: 'Walkthrough',
    features: 'Features',
    download: 'Download',
    downloadCta: 'Download',
  },
  footer: {
    tagline:
      'Calm, one-click app sandboxing for Linux, WSL2, and macOS. Built to keep your files, accounts, and privacy in your hands.',
    replayIntro: 'Replay intro',
    github: 'GitHub',
    docs: 'Documentation',
    engine: 'sandbox-runtime',
    license: 'GPL-2.0 License',
  },
  home: {
    badge: 'v{version} · Linux, WSL2 & macOS',
    title: 'Decide what your apps—and AI agents—can reach.',
    subtitle:
      'Apps can be a little nosy, and AI helpers love to wander. Sandbox-It gives each one a tidy workspace with only the folders, websites, and devices you say yes to.',
    primaryCta: 'Take the walkthrough',
    secondaryCta: 'Download v{version}',
    heroScreenshot: {
      alt: 'Sandbox-It main window showing Claude Code running inside a protected sandbox with a live status badge.',
      caption: 'Claude Code running safely inside Sandbox-It — no commands to memorize.',
      windowTitle: 'Sandbox-It — Protected Session',
    },
    problemEyebrow: 'Why sandbox?',
    problemTitle: 'Your apps don’t need the keys to the whole house.',
    problemSubtitle:
      'A chat app or coding helper only needs a few folders and sites — not your entire computer.',
    problems: [
      {
        number: '01',
        title: 'Everyday apps are a bit too curious',
        body: 'By default, most desktop apps can peek at your documents, browser profiles, and saved logins — even when they have no reason to.',
      },
      {
        number: '02',
        title: 'AI helpers are eager—sometimes too eager',
        body: 'Coding agents and AI tools read files, run commands, and improvise. Giving them a clear workspace keeps your SSH keys, cloud tokens, and personal folders out of the splash zone.',
      },
      {
        number: '03',
        title: 'OS sandboxing usually takes a manual',
        body: 'Your operating system already has great built-in walls (bubblewrap, seccomp, Seatbelt), but setting them up by hand is nobody’s idea of a fun afternoon.',
      },
    ],
    promiseEyebrow: 'How Sandbox-It helps',
    promiseTitle: 'Solid protection in three easy steps.',
    promiseSubtitle:
      'Sandbox-It handles the tricky setup behind the scenes, so anyone can sandbox an app in under a minute.',
    steps: [
      {
        number: '1',
        title: 'Pick an app',
        body: 'Choose from your installed apps or type a command. Sandbox-It recognizes around 21,500 known apps automatically.',
      },
      {
        number: '2',
        title: 'Pick a protection level',
        body: 'Choose Strict, Balanced, or Open in one click. Every preset keeps the app working while hiding what it doesn’t need.',
      },
      {
        number: '3',
        title: 'Stay in control',
        body: 'Launch normally and see blocked attempts live. Allow or deny anything in one click — no terminal required.',
      },
    ],
    nextTitle: 'Want to see every screen up close?',
    nextBody:
      'Follow the 5-step walkthrough to see how adding an app, picking a preset, and reviewing live activity actually feels.',
    nextCta: 'Start the walkthrough',
  },
  walkthrough: {
    eyebrow: 'Guided walkthrough',
    title: 'How to sandbox any app, step by step.',
    subtitle:
      'One idea at a time. No jargon required. Everything below uses real screenshots from Sandbox-It.',
    progressAria: 'Walkthrough steps',
    progressItems: [
      { href: '#step-add', label: '1. Add app' },
      { href: '#step-preset', label: '2. Preset' },
      { href: '#step-tabs', label: '3. 7 Tabs' },
      { href: '#step-activity', label: '4. Activity' },
      { href: '#step-launch', label: '5. Launch' },
    ],
    step1: {
      label: 'Step 1 of 5',
      title: 'Add any app in seconds',
      body: 'Click Add, pick an installed app or command, and Sandbox-It fills in the smart defaults for you. Its built-in catalog knows around 21,500 Linux and macOS apps — and if you add a brand-new script, it gently guesses the right category.',
      switcherAria: 'Choose wizard example',
      catalogTab: 'Any app (Catalog)',
      inferenceTab: 'AI agents & local models',
      catalogNote:
        'Recognized apps jump straight to choosing a protection level — no manual rules needed.',
      inferenceNote:
        'For AI agents, Sandbox-It checks which local model servers you run (Ollama, LM Studio, llama.cpp, vLLM, and more) and allows only the ones you pick.',
      catalogShot: {
        alt: 'Sandbox-It Add App wizard recognizing an application from the built-in catalog and offering protection presets.',
        caption: 'Automatic catalog recognition skips guesswork and recommends a safe starting preset.',
        windowTitle: 'Add Application — Catalog Recognition',
      },
      inferenceShot: {
        alt: 'Sandbox-It Add App wizard inference server step showing Ollama reachable and LM Studio installed hint.',
        caption: 'Pick only the local AI servers this agent is allowed to talk to.',
        windowTitle: 'Add Application — Local AI Servers',
      },
    },
    step2: {
      label: 'Step 2 of 5',
      title: 'Pick a protection level with one click',
      body: 'Every app category comes with ready-made presets labeled Strict, Balanced, or Open. Change a setting later and Sandbox-It clearly marks what you modified — or save your tuned setup as a custom preset to reuse.',
      bullets: [
        '9 app categories and 23 built-in presets tailored for browsers, AI agents, chat apps, media tools, and CLI tools.',
        'Save any customized profile as a reusable custom preset for that category or for every app.',
        'The Overview screen always shows a plain summary of what is allowed right now.',
      ],
      shot: {
        alt: 'Sandbox-It Overview tab for Google Chrome showing protection level presets, a customized badge, and custom presets.',
        caption: 'Google Chrome Overview: pick a preset once, or tweak and save your own.',
        windowTitle: 'Overview — Protection Level Presets',
      },
    },
    step3: {
      label: 'Step 3 of 5',
      title: 'Explore all 7 configuration tabs',
      body: 'Click any tab below to see what lives inside it. Each tab controls one clear part of the sandbox, so you never have to dig through a single giant settings wall.',
      appHeaderName: 'Claude Code',
      appHeaderSub: 'ai-agent · Local Coding preset',
      protectedBadge: 'Protected',
      tablistAria: 'Sandbox-It configuration tabs',
      expertNoteTitle: 'Beginner-friendly by default — Expert mode when you want it',
      expertNoteBody:
        'Each app has an Expert mode switch that stays off by default. Turn it on only if you want advanced knobs like device nodes, local port binding, Unix sockets, or macOS Mach lookup.',
      tabs: [
        {
          id: 'overview',
          label: 'Overview',
          screenshot: 'tab-overview',
          summary: 'A calm snapshot of what this app can touch, plus one-click protection presets.',
          points: [
            'See granted folders, websites, and hardware at a single glance.',
            'Switch between built-in or saved custom presets with one click.',
            'Spot immediately if a preset has been modified or needs attention.',
          ],
          screenshotMeta: {
            alt: 'Sandbox-It Overview tab showing summary cards and protection presets.',
            caption: 'Overview puts the full safety summary and presets in one quiet place.',
            windowTitle: 'Tab 1 — Overview',
          },
        },
        {
          id: 'files',
          label: 'Files & folders',
          screenshot: 'tab-files',
          summary: 'Decide which folders the app is allowed to read or save files into.',
          points: [
            'Grant only the folders it actually needs, like a single project folder or Downloads.',
            'Keep sensitive folders off-limits so accidental edits never happen.',
            'The app’s own config folder stays protected from broken deny rules automatically.',
          ],
          screenshotMeta: {
            alt: 'Sandbox-It Files & folders tab showing allowed write folders and denied paths.',
            caption: 'Limit file access to specific folders instead of your entire home directory.',
            windowTitle: 'Tab 2 — Files & folders',
          },
        },
        {
          id: 'network',
          label: 'Network',
          screenshot: 'tab-network',
          summary: 'Choose exactly which websites, addresses, and ports the app may contact.',
          points: [
            'Allow specific domains, wildcards, IPv4/IPv6 rules, or exact host:port entries.',
            'Open internet is always an explicit choice — never a hidden wildcard.',
            'AI agent profiles include the Inference Servers card right here for local models.',
          ],
          screenshotMeta: {
            alt: 'Sandbox-It Network tab showing allowed domains and local AI inference server controls.',
            caption: 'Allow only the websites and model servers each app needs to function.',
            windowTitle: 'Tab 3 — Network',
          },
        },
        {
          id: 'hardware',
          label: 'Hardware & devices',
          screenshot: 'tab-hardware',
          summary: 'Turn screen, graphics, microphone, camera, clipboard, and terminal access on or off.',
          points: [
            'Keep webcam and microphone blocked until you actually need them for a call.',
            'Capabilities an app needs to open at all are gently locked so it won’t crash.',
            'On macOS, Seatbelt-specific toggles like Apple Events and process signals appear here.',
          ],
          screenshotMeta: {
            alt: 'Sandbox-It Hardware & devices tab showing locked Display toggle and optional audio, camera, and clipboard switches.',
            caption: 'Clear switches for your screen, sound, camera, GPU, and clipboard.',
            windowTitle: 'Tab 4 — Hardware & devices',
          },
        },
        {
          id: 'credentials',
          label: 'Credentials',
          screenshot: 'tab-credentials',
          summary: 'Keep your secret keys, login files, and environment tokens tucked neatly out of sight.',
          points: [
            'Block or mask folders like ~/.ssh, ~/.aws, and token files per application.',
            'Keep secret environment variables out of apps that don’t need them.',
            'On macOS, file masking automatically falls back to denying access safely.',
          ],
          screenshotMeta: {
            alt: 'Sandbox-It Credentials tab hiding SSH keys, AWS credentials, and secret environment variables.',
            caption: 'Keep passwords, SSH keys, and API tokens invisible to apps that don’t need them.',
            windowTitle: 'Tab 5 — Credentials',
          },
        },
        {
          id: 'activity',
          label: 'Activity',
          screenshot: 'tab-activity',
          summary: 'Watch every blocked or allowed attempt in real time and decide in one click.',
          points: [
            'Repeated events group into a single neat row with a counter you can expand.',
            'Allow or deny blocked websites immediately without even restarting the app.',
            'Filter quickly by keyword, kind, or failed backend services.',
          ],
          screenshotMeta: {
            alt: 'Sandbox-It Activity tab showing grouped blocked network and file attempts with Allow and Deny buttons.',
            caption: 'Clear, human-readable activity logs with one-click Allow and Deny, plus read/write grants for blocked paths.',
            windowTitle: 'Tab 6 — Activity',
          },
        },
        {
          id: 'launch',
          label: 'Launch',
          screenshot: 'tab-launch',
          summary: 'Control how the app starts — inside Sandbox-It or straight from your app menu.',
          points: [
            'Set the working folder and optional startup arguments.',
            'Declare companion backend services so they run inside the exact same sandbox.',
            'Install or remove a native app launcher for your desktop menu with one button.',
          ],
          screenshotMeta: {
            alt: 'Sandbox-It Launch tab showing working directory, declared Ollama backend, and installed native launcher.',
            caption: 'Run from Sandbox-It or add a sandboxed shortcut straight to your normal app menu.',
            windowTitle: 'Tab 7 — Launch',
          },
        },
      ],
    },
    step4: {
      label: 'Step 4 of 5',
      title: 'See what an app tries — and say yes or no',
      body: 'No mystery errors. When a running app asks for a website or file that isn’t on its list yet, it shows up neatly grouped in the Activity tab.',
      bullets: [
        'One-click Allow or Deny for blocked websites updates the running session live.',
        'File rules are fixed when the app starts, so allowing a folder offers a simple one-click Restart.',
        'Use it as a learn mode: watch what an app actually asks for, then tighten everything else.',
      ],
      safetyTitle: 'Built-in crash prevention',
      safetyBody:
        'Sandbox-It prevents common lockouts automatically: essential capabilities for that app type are locked or warned, and if a rule blocks the app’s own config folder, Sandbox-It allows it safely and tells you clearly.',
      shot: {
        alt: 'Sandbox-It Activity tab displaying grouped blocked attempts with one-click Allow and Deny actions.',
        caption: 'You decide what gets through — one simple button at a time.',
        windowTitle: 'Activity — Live Review & One-Click Controls',
      },
    },
    step5: {
      label: 'Step 5 of 5',
      title: 'Launch from Sandbox-It — or your regular app menu',
      body: 'Once an app is set up, you don’t even have to open Sandbox-It every time. Install a native launcher and start it sandboxed straight from your normal desktop menu on Linux or macOS.',
      bullets: [
        'Creates a standard .desktop entry on any Linux distro or WSL2, and a wrapper .app bundle in ~/Applications on macOS.',
        'Single-instance guard: if the app is already running unprotected, Sandbox-It asks to stop it first before launching sandboxed.',
        'Declared backends start right inside the same sandbox, and the system tray keeps running sessions one click away.',
      ],
      shot: {
        alt: 'Sandbox-It Launch tab showing declared backend service and installed native launcher.',
        caption: 'Same icon, same app menu — just quietly protected every time you open it.',
        windowTitle: 'Launch — Native Launchers & Backends',
      },
    },
    nextTitle: 'Ready to see how it keeps things safe?',
    nextBody:
      'Review what Sandbox-It protects against, what it honestly doesn’t claim to solve, and how Linux, WSL2, and macOS are supported.',
    nextCta: 'Explore safety & features',
    skipToDownload: 'Or jump straight to Download',
  },
  features: {
    eyebrow: 'Safety & features',
    title: 'Clear protection. Honest limits.',
    subtitle:
      'Sandbox-It uses your operating system’s built-in sandbox rules — no nagging popups — and stays upfront about what it can and can’t do.',
    protectsTitle: 'Everyday peace of mind',
    protectsSubtitle:
      'Four common worries that disappear when every app only sees what it actually needs.',
    pillars: [
      {
        title: 'Private keys stay private',
        body: 'Keep SSH keys, cloud credentials, and secret token files neatly hidden or masked per app.',
        example: 'Example: a code helper can edit your project without ever seeing ~/.ssh or ~/.aws.',
      },
      {
        title: 'No surprise phone-homes',
        body: 'Outgoing network access uses clear allowlists by domain and port. Open internet is always your choice.',
        example: 'Example: block unknown telemetry servers while keeping the one site you actually use.',
      },
      {
        title: 'No stray file edits',
        body: 'If an over-enthusiastic AI agent or rogue package tries to touch unrelated files, the OS politely says no.',
        example: 'Example: allow writing to one project folder while the rest of your home stays out of reach.',
      },
      {
        title: 'Camera & mic only when invited',
        body: 'Camera, microphone, display, GPU, clipboard, and terminal access are simple on/off choices.',
        example: 'Example: give your browser full web access with webcam and mic turned off.',
      },
    ],
    honestyTitle: 'Early development — transparent by design',
    honestyBody:
      'Sandbox-It is pre-1.0 experimental software. Enforcement runs through @bramvanoploo/sandbox-runtime (bubblewrap + seccomp on Linux/WSL2, Seatbelt on macOS), and today it is best-effort rather than a hardened high-assurance boundary.',
    honestyLimits: [
      'Does not protect against a compromised operating system kernel.',
      'Does not replace a dedicated password or secret manager.',
      'Does not sandbox the Sandbox-It GUI window itself.',
      'Rules apply per app rather than per individual child process inside that app.',
    ],
    builtInTitle: 'Everything else built in',
    builtInSubtitle: 'Thoughtful automation that removes manual upkeep day after day.',
    highlights: [
      {
        title: '~21,500-app catalog',
        body: 'Instant recognition for popular Linux and macOS apps, mapping straight to the right category and starter preset.',
      },
      {
        title: 'AI inference server guard',
        body: 'Probe Ollama, LM Studio, llama.cpp, vLLM, and more — allow only the loopback endpoints you select.',
      },
      {
        title: 'Crash prevention & own-folder safety',
        body: 'Required capabilities are guarded, own config folders stay writable, and broken profiles are flagged on Overview.',
      },
      {
        title: 'Native launchers & declared backends',
        body: 'Run sandboxed from your normal app menu, with helper services started inside the very same sandbox.',
      },
      {
        title: 'System tray & login autostart',
        body: 'Keep active sessions visible in the tray (with optional per-app icons) and prevent closing out from under a running app.',
      },
      {
        title: 'Diagnostics & signed self-updates',
        body: 'Built-in environment checks explain missing dependencies clearly, with signed auto-updates for AppImage and macOS .app.',
      },
    ],
    diagnosticsShot: {
      alt: 'Sandbox-It System & Diagnostics screen reporting Linux environment status, bubblewrap, socat, display server, and audio setup.',
      caption: 'System & Diagnostics checks your computer once and explains anything missing in plain English.',
      windowTitle: 'System & Diagnostics — Health Check',
    },
    platformsTitle: 'Supported platforms',
    platformsSubtitle: 'One calm interface across Linux desktops, WSL2, and macOS.',
    tableHeaders: {
      platform: 'Platform',
      engine: 'Sandbox engine',
      launchers: 'Native launchers',
      notes: 'Notes',
    },
    platforms: [
      {
        name: 'Linux (X11 / Wayland, all WMs & DEs)',
        engine: 'bubblewrap + seccomp',
        launchers: '.desktop in ~/.local/share/applications',
        notes: 'Requires bwrap and socat; XDG autostart supported.',
      },
      {
        name: 'WSL2 / WSLg',
        engine: 'bubblewrap + seccomp',
        launchers: '.desktop entries',
        notes: 'Supports /mnt/wslg and /dev/dxg; host AI servers need Windows host IP unless mirrored.',
      },
      {
        name: 'macOS (Apple Silicon & Intel)',
        engine: 'Seatbelt (sandbox-exec)',
        launchers: 'Wrapper .app in ~/Applications',
        notes: 'Universal binary; LaunchAgent autostart; TCC & Gatekeeper apply to wrapper apps.',
      },
    ],
    noWindowsNote: 'Native Windows is not currently supported (use WSL2 / WSLg on Windows machines).',
    nextTitle: 'Ready to try Sandbox-It?',
    nextBody: 'Grab the latest release for your platform and sandbox your first app in about a minute.',
    nextCta: 'Go to Download',
  },
  download: {
    eyebrow: 'Download',
    title: 'Get Sandbox-It v{version}',
    subtitle:
      'Free, open-source (GPL-2.0), and built directly from GitHub Releases. Choose your system below.',
    releaseBadge: 'Latest release: v{version}',
    licenseBadge: 'GPL-2.0 Open Source',
    releaseNotesLink: 'Read release notes',
    tablistAria: 'Choose your operating system',
    tabs: {
      linux: 'Linux',
      macos: 'macOS',
      wsl2: 'WSL2 / WSLg',
    },
    recommendedBadge: 'Recommended',
    autoUpdatesNote: 'Supports signed automatic updates',
    linux: {
      appImageTitle: 'AppImage (x86_64)',
      appImageBody:
        'Works across almost every Linux distribution with no installer required. Best choice if you want automatic in-app updates.',
      appImageButton: 'Download AppImage',
      appImageMeta: 'x86_64 only · Signed auto-updates',
      debTitle: 'Debian / Ubuntu (.deb)',
      debBody: 'Native package for Ubuntu, Debian, Linux Mint, Pop!_OS, and derivatives.',
      rpmTitle: 'Fedora / RHEL (.rpm)',
      rpmBody: 'Native package for Fedora, openSUSE, and RPM-based distributions.',
      x64Label: 'Download x86_64',
      arm64Label: 'Download ARM64',
      depsTitle: 'Linux runtime dependencies',
      depsBody:
        'Make sure bubblewrap (bwrap) and socat are installed. If either is missing, Sandbox-It’s System & Diagnostics view tells you right away.',
    },
    macos: {
      dmgTitle: 'Universal Installer (.dmg)',
      dmgBody:
        'One download for both Apple Silicon (M-series) and Intel Macs. Drag Sandbox-It into Applications and open it.',
      dmgButton: 'Download Universal .dmg',
      dmgMeta: 'Apple Silicon & Intel · Signed auto-updates',
      noteTitle: 'macOS note',
      noteBody:
        'Uses Apple’s built-in Seatbelt (sandbox-exec) engine and creates native wrapper .app launchers in ~/Applications. Standard macOS privacy prompts (TCC) and Gatekeeper apply to wrapper apps.',
    },
    wsl2: {
      title: 'Running on WSL2 / WSLg',
      body: 'Install the Linux .deb package or x86_64 AppImage inside your WSL2 distribution. Sandbox-It works with /mnt/wslg for desktop apps and /dev/dxg for GPU acceleration.',
      debX64Button: '.deb (x86_64)',
      debArm64Button: '.deb (ARM64)',
      appImageButton: 'AppImage (x86_64)',
      noteTitle: 'Connecting to local AI servers on Windows',
      noteBody:
        'If Ollama or LM Studio runs on the Windows side rather than inside WSL2, allow the Windows host IP address unless mirrored networking is enabled in WSL2.',
    },
    allAssetsLink: 'Browse all release files & signatures on GitHub',
    firstMinuteTitle: 'Your first 60 seconds',
    firstMinuteSteps: [
      {
        number: '1',
        title: 'Install & open Sandbox-It',
        body: 'Launch Sandbox-It and glance at System & Diagnostics if you want to double-check your computer is ready.',
      },
      {
        number: '2',
        title: 'Click Add and pick any app',
        body: 'The built-in catalog recognizes popular apps automatically and suggests a balanced preset in one click.',
      },
      {
        number: '3',
        title: 'Launch — or add a menu shortcut',
        body: 'Click Launch to watch live activity, or install a native launcher to run it sandboxed from your normal app menu.',
      },
    ],
    linksTitle: 'Helpful links',
    links: {
      github: 'Source code on GitHub',
      usage: 'Usage guide',
      architecture: 'How it works under the hood',
      runtime: 'sandbox-runtime engine',
    },
  },
};
