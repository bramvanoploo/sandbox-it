export type Locale =
  | 'en'
  | 'zh'
  | 'hi'
  | 'es'
  | 'ar'
  | 'fr'
  | 'bn'
  | 'pt'
  | 'nl'
  | 'sv'
  | 'fi'
  | 'it'
  | 'de'
  | 'ja';

export interface LocaleMeta {
  code: Locale;
  nativeName: string;
  englishName: string;
  dir: 'ltr' | 'rtl';
}

export type TabId =
  | 'overview'
  | 'files'
  | 'network'
  | 'hardware'
  | 'credentials'
  | 'activity'
  | 'launch';

export interface ScreenshotMeta {
  alt: string;
  caption: string;
  windowTitle: string;
}

export interface WalkthroughTabCopy {
  id: TabId;
  label: string;
  screenshot: string;
  summary: string;
  points: string[];
  screenshotMeta: ScreenshotMeta;
}

export interface Messages {
  meta: {
    description: string;
    titles: {
      home: string;
      walkthrough: string;
      features: string;
      download: string;
    };
  };
  common: {
    skipToContent: string;
    brandLabel: string;
    zoomHint: string;
    closeLightbox: string;
    openMenu: string;
    closeMenu: string;
    switchToLight: string;
    switchToDark: string;
    languageLabel: string;
    nextStepLabel: string;
    backToTop: string;
    badgeVersion: string;
  };
  splash: {
    ariaLabel: string;
    caption: string;
    skipHint: string;
  };
  earlyDev: {
    badge: string;
    splashLabel: string;
    bannerText: string;
  };
  nav: {
    primaryAria: string;
    home: string;
    walkthrough: string;
    features: string;
    download: string;
    downloadCta: string;
  };
  footer: {
    tagline: string;
    replayIntro: string;
    github: string;
    docs: string;
    engine: string;
    license: string;
  };
  home: {
    badge: string;
    title: string;
    subtitle: string;
    primaryCta: string;
    secondaryCta: string;
    heroScreenshot: ScreenshotMeta;
    problemEyebrow: string;
    problemTitle: string;
    problemSubtitle: string;
    problems: Array<{
      number: string;
      title: string;
      body: string;
    }>;
    promiseEyebrow: string;
    promiseTitle: string;
    promiseSubtitle: string;
    steps: Array<{
      number: string;
      title: string;
      body: string;
    }>;
    nextTitle: string;
    nextBody: string;
    nextCta: string;
  };
  walkthrough: {
    eyebrow: string;
    title: string;
    subtitle: string;
    progressAria: string;
    progressItems: Array<{
      href: string;
      label: string;
    }>;
    step1: {
      label: string;
      title: string;
      body: string;
      switcherAria: string;
      catalogTab: string;
      inferenceTab: string;
      catalogNote: string;
      inferenceNote: string;
      catalogShot: ScreenshotMeta;
      inferenceShot: ScreenshotMeta;
    };
    step2: {
      label: string;
      title: string;
      body: string;
      bullets: string[];
      shot: ScreenshotMeta;
    };
    step3: {
      label: string;
      title: string;
      body: string;
      appHeaderName: string;
      appHeaderSub: string;
      protectedBadge: string;
      tablistAria: string;
      expertNoteTitle: string;
      expertNoteBody: string;
      tabs: WalkthroughTabCopy[];
    };
    step4: {
      label: string;
      title: string;
      body: string;
      bullets: string[];
      safetyTitle: string;
      safetyBody: string;
      shot: ScreenshotMeta;
    };
    step5: {
      label: string;
      title: string;
      body: string;
      bullets: string[];
      shot: ScreenshotMeta;
    };
    nextTitle: string;
    nextBody: string;
    nextCta: string;
    skipToDownload: string;
  };
  features: {
    eyebrow: string;
    title: string;
    subtitle: string;
    protectsTitle: string;
    protectsSubtitle: string;
    pillars: Array<{
      title: string;
      body: string;
      example: string;
    }>;
    honestyTitle: string;
    honestyBody: string;
    honestyLimits: string[];
    builtInTitle: string;
    builtInSubtitle: string;
    highlights: Array<{
      title: string;
      body: string;
    }>;
    diagnosticsShot: ScreenshotMeta;
    platformsTitle: string;
    platformsSubtitle: string;
    tableHeaders: {
      platform: string;
      engine: string;
      launchers: string;
      notes: string;
    };
    platforms: Array<{
      name: string;
      engine: string;
      launchers: string;
      notes: string;
    }>;
    noWindowsNote: string;
    nextTitle: string;
    nextBody: string;
    nextCta: string;
  };
  download: {
    eyebrow: string;
    title: string;
    subtitle: string;
    releaseBadge: string;
    licenseBadge: string;
    releaseNotesLink: string;
    tablistAria: string;
    tabs: {
      linux: string;
      macos: string;
      wsl2: string;
    };
    recommendedBadge: string;
    autoUpdatesNote: string;
    linux: {
      appImageTitle: string;
      appImageBody: string;
      appImageButton: string;
      appImageMeta: string;
      debTitle: string;
      debBody: string;
      rpmTitle: string;
      rpmBody: string;
      x64Label: string;
      arm64Label: string;
      depsTitle: string;
      depsBody: string;
    };
    macos: {
      dmgTitle: string;
      dmgBody: string;
      dmgButton: string;
      dmgMeta: string;
      noteTitle: string;
      noteBody: string;
    };
    wsl2: {
      title: string;
      body: string;
      debX64Button: string;
      debArm64Button: string;
      appImageButton: string;
      noteTitle: string;
      noteBody: string;
    };
    allAssetsLink: string;
    firstMinuteTitle: string;
    firstMinuteSteps: Array<{
      number: string;
      title: string;
      body: string;
    }>;
    linksTitle: string;
    links: {
      github: string;
      usage: string;
      architecture: string;
      runtime: string;
    };
  };
}
