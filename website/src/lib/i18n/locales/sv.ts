import type { Messages } from '../types';

export const sv: Messages = {
  meta: {
    description:
      'Sandbox-It ger dig enkel kontroll med ett klick över vad appar och AI-agenter får använda på Linux, WSL2 och macOS.',
    titles: {
      home: 'Sandbox-It — Enkel sandboxing för appar och AI-agenter',
      walkthrough: 'Guide — Sandbox-It',
      features: 'Säkerhet och funktioner — Sandbox-It',
      download: 'Ladda ner — Sandbox-It',
    },
  },
  common: {
    skipToContent: 'Hoppa till huvudinnehåll',
    brandLabel: 'Sandbox-It startsida',
    zoomHint: 'Klicka för att förstora',
    closeLightbox: 'Stäng förstorad skärmbild',
    openMenu: 'Öppna meny',
    closeMenu: 'Stäng meny',
    switchToLight: 'Byt till ljust tema',
    switchToDark: 'Byt till mörkt tema',
    languageLabel: 'Språk',
    nextStepLabel: 'Nästa steg',
    backToTop: 'Tillbaka till toppen',
    badgeVersion: 'v{version}',
  },
  splash: {
    ariaLabel: 'Laddar Sandbox-It',
    caption: 'Laddar Sandbox-It…',
    skipHint: 'Klicka var som helst för att hoppa över',
  },
  earlyDev: {
    badge: 'Tidig & aktiv utveckling',
    splashLabel: 'Tidig & aktiv utveckling — förvänta dig buggar och saknade funktioner',
    bannerText:
      'Sandbox-It är i tidig, aktiv utveckling. Det kommer garanterat att innehålla buggar, skavanker och saknad funktionalitet — använd med försiktighet.',
  },
  nav: {
    primaryAria: 'Huvudnavigering',
    home: 'Hem',
    walkthrough: 'Guide',
    features: 'Funktioner',
    download: 'Ladda ner',
    downloadCta: 'Ladda ner',
  },
  footer: {
    tagline:
      'Lugn sandboxing med ett klick för Linux, WSL2 och macOS. Byggd för att hålla dina filer, konton och din integritet i dina händer.',
    replayIntro: 'Spela upp intro igen',
    github: 'GitHub',
    docs: 'Dokumentation',
    engine: 'sandbox-runtime',
    license: 'GPL-2.0-licens',
  },
  home: {
    badge: 'v{version} · Linux, WSL2 & macOS',
    title: 'Bestäm vad dina appar — och AI-agenter — får nå.',
    subtitle:
      'Appar kan vara lite nyfikna, och AI-hjälpare älskar att strosa runt. Sandbox-It ger varje app en prydlig arbetsyta med bara de mappar, webbplatser och enheter du säger ja till.',
    primaryCta: 'Följ guiden',
    secondaryCta: 'Ladda ner v{version}',
    heroScreenshot: {
      alt: 'Sandbox-It huvudfönster med Claude Code i en skyddad sandbox och aktiv statusbricka.',
      caption: 'Claude Code körs säkert i Sandbox-It — utan kommandon att komma ihåg.',
      windowTitle: 'Sandbox-It — Skyddad session',
    },
    problemEyebrow: 'Varför sandboxing?',
    problemTitle: 'Dina appar behöver inte nycklarna till hela huset.',
    problemSubtitle:
      'En chattapp eller kodhjälpare behöver bara några mappar och sajter — inte hela din dator.',
    problems: [
      {
        number: '01',
        title: 'Vanliga appar är lite för nyfikna',
        body: 'Som standard kan de flesta program kika i dina dokument, webbläsarprofiler och sparade inloggningar — även utan någon bra anledning.',
      },
      {
        number: '02',
        title: 'AI-hjälpare är ivriga — ibland lite väl ivriga',
        body: 'Kodagenter och AI-verktyg läser filer, kör kommandon och improviserar. En tydlig arbetsyta håller SSH-nycklar, molntokens och privata mappar utom skotthåll.',
      },
      {
        number: '03',
        title: 'OS-sandboxing kräver oftast en handbok',
        body: 'Ditt operativsystem har redan bra inbyggda väggar (bubblewrap, seccomp, Seatbelt), men att ställa in dem för hand är ingens idé om en kul eftermiddag.',
      },
    ],
    promiseEyebrow: 'Så hjälper Sandbox-It',
    promiseTitle: 'Tryggt skydd i tre enkla steg.',
    promiseSubtitle:
      'Sandbox-It sköter det kluriga i bakgrunden så att vem som helst kan sandboxa en app på under en minut.',
    steps: [
      {
        number: '1',
        title: 'Välj en app',
        body: 'Välj en installerad app eller skriv ett kommando. Sandbox-It känner igen omkring 21 500 appar automatiskt.',
      },
      {
        number: '2',
        title: 'Välj skyddsnivå',
        body: 'Välj Strikt, Balanserad eller Öppen med ett klick. Varje förval låter appen fungera samtidigt som allt onödigt döljs.',
      },
      {
        number: '3',
        title: 'Behåll kontrollen',
        body: 'Starta som vanligt och se blockerade försök i realtid. Tillåt eller blockera med ett klick — utan terminal.',
      },
    ],
    nextTitle: 'Vill du se varje skärm på nära håll?',
    nextBody:
      'Följ guiden i 5 steg för att se hur enkelt det är att lägga till en app, välja förval och granska aktivitet live.',
    nextCta: 'Starta guiden',
  },
  walkthrough: {
    eyebrow: 'Guidad genomgång',
    title: 'Skydda vilken app som helst, steg för steg.',
    subtitle:
      'En idé i taget. Inget krångligt fackspråk. Alla bilder nedan är riktiga skärmbilder från Sandbox-It.',
    progressAria: 'Steg i guiden',
    progressItems: [
      { href: '#step-add', label: '1. Lägg till' },
      { href: '#step-preset', label: '2. Förval' },
      { href: '#step-tabs', label: '3. 7 flikar' },
      { href: '#step-activity', label: '4. Aktivitet' },
      { href: '#step-launch', label: '5. Starta' },
    ],
    step1: {
      label: 'Steg 1 av 5',
      title: 'Lägg till en app på några sekunder',
      body: 'Klicka på Lägg till, välj en app eller ett kommando så fyller Sandbox-It i smarta standardinställningar. Katalogen känner igen cirka 21 500 Linux- och macOS-appar — och gissar rätt kategori för egna skript.',
      switcherAria: 'Välj exempel',
      catalogTab: 'Valfri app (Katalog)',
      inferenceTab: 'AI-agenter & lokala modeller',
      catalogNote:
        'Igenkända appar hoppar direkt till valet av skyddsnivå — inga manuella regler behövs.',
      inferenceNote:
        'För AI-agenter kollar Sandbox-It vilka lokala modellservrar du kör (Ollama, LM Studio, llama.cpp, vLLM m.fl.) och tillåter bara de du väljer.',
      catalogShot: {
        alt: 'Sandbox-It-guiden som känner igen en app från katalogen och föreslår skyddsförval.',
        caption: 'Automatisk igenkänning tar bort gissandet och föreslår en trygg startnivå.',
        windowTitle: 'Lägg till app — Katalog',
      },
      inferenceShot: {
        alt: 'Steget för AI-servrar som visar att Ollama går att nå samt tips om LM Studio.',
        caption: 'Tillåt bara de lokala AI-servrar som agenten får prata med.',
        windowTitle: 'Lägg till app — Lokala AI-servrar',
      },
    },
    step2: {
      label: 'Steg 2 av 5',
      title: 'Välj skyddsnivå med ett klick',
      body: 'Varje kategori har färdiga förval märkta Strikt, Balanserad eller Öppen. Ändrar du något senare visar Sandbox-It exakt vad som ändrats — och du kan spara det som ett eget förval.',
      bullets: [
        '9 appkategorier och 23 inbyggda förval för webbläsare, AI-agenter, chatt, media och CLI-verktyg.',
        'Spara valfri anpassad profil som ett eget återanvändbart förval.',
        'Översikten visar alltid enkelt vad som är tillåtet just nu.',
      ],
      shot: {
        alt: 'Fliken Översikt för Google Chrome med skyddsförval och märkning för anpassat.',
        caption: 'Google Chrome Översikt: välj ett förval eller justera och spara ditt eget.',
        windowTitle: 'Översikt — Skyddsnivåer',
      },
    },
    step3: {
      label: 'Steg 3 av 5',
      title: 'Utforska alla 7 flikar',
      body: 'Klicka på en flik för att se vad den styr. Varje flik sköter en tydlig del av sandboxen så du slipper en stor vägg med inställningar.',
      appHeaderName: 'Claude Code',
      appHeaderSub: 'ai-agent · Local Coding-förval',
      protectedBadge: 'Skyddad',
      tablistAria: 'Inställningsflikar i Sandbox-It',
      expertNoteTitle: 'Enkel som standard — Expertläge när du vill',
      expertNoteBody:
        'Varje app har en växel för Expertläge som är av som standard. Slå bara på den för avancerade val som enhetsnoder, lokala portar, Unix-sockets eller macOS Mach lookup.',
      tabs: [
        {
          id: 'overview',
          label: 'Översikt',
          screenshot: 'tab-overview',
          summary: 'En lugn sammanfattning av vad appen får komma åt, plus förval med ett klick.',
          points: [
            'Se tillåtna mappar, webbplatser och hårdvara på ett ögonblick.',
            'Byt mellan inbyggda och egna förval med ett klick.',
            'Märk direkt om ett förval har ändrats eller behöver ses över.',
          ],
          screenshotMeta: {
            alt: 'Fliken Översikt med sammanfattningskort och skyddsförval.',
            caption: 'Översikten samlar säkerhetssammanfattning och förval på ett lugnt ställe.',
            windowTitle: 'Flik 1 — Översikt',
          },
        },
        {
          id: 'files',
          label: 'Filer & mappar',
          screenshot: 'tab-files',
          summary: 'Bestäm vilka mappar appen får läsa eller spara filer i.',
          points: [
            'Ge bara tillgång till det som behövs, som en projektmapp eller Hämtade filer.',
            'Håll känsliga mappar förbjudna så att inga misstag råkar ske.',
            'Appens egen konfigurationsmapp skyddas automatiskt mot trasiga blockeringar.',
          ],
          screenshotMeta: {
            alt: 'Fliken Filer och mappar med tillåtna och blockerade sökvägar.',
            caption: 'Begränsa filåtkomst till valda mappar istället för hela din hemmapp.',
            windowTitle: 'Flik 2 — Filer & mappar',
          },
        },
        {
          id: 'network',
          label: 'Nätverk',
          screenshot: 'tab-network',
          summary: 'Välj exakt vilka webbplatser, adresser och portar appen får kontakta.',
          points: [
            'Tillåt domäner, jokertecken, IPv4/IPv6-regler eller exakta host:port-par.',
            'Öppet internet är alltid ett aktivt val — aldrig ett dolt jokertecken.',
            'AI-agenter visar kortet för lokala Inference-servrar direkt här.',
          ],
          screenshotMeta: {
            alt: 'Fliken Nätverk med tillåtna domäner och lokala AI-servrar.',
            caption: 'Tillåt bara de webbplatser och modellservrar som appen behöver.',
            windowTitle: 'Flik 3 — Nätverk',
          },
        },
        {
          id: 'hardware',
          label: 'Hårdvara & enheter',
          screenshot: 'tab-hardware',
          summary: 'Slå på eller av skärm, GPU, mikrofon, kamera, urklipp och terminal.',
          points: [
            'Håll kamera och mikrofon avstängda tills du verkligen ska ha ett samtal.',
            'Nödvändiga funktioner låses varsamt så appen inte kraschar.',
            'På macOS visas Seatbelt-val som Apple Events och processignaler här.',
          ],
          screenshotMeta: {
            alt: 'Fliken Hårdvara med låst skärmåtkomst och reglage för ljud, kamera och urklipp.',
            caption: 'Tydliga reglage för skärm, ljud, kamera, GPU och urklipp.',
            windowTitle: 'Flik 4 — Hårdvara & enheter',
          },
        },
        {
          id: 'credentials',
          label: 'Inloggningar',
          screenshot: 'tab-credentials',
          summary: 'Håll hemliga nycklar, inloggningsfiler och tokens prydligt utom synhåll.',
          points: [
            'Blockera eller maskera ~/.ssh, ~/.aws och tokenfiler per app.',
            'Håll hemliga miljövariabler borta från appar som inte behöver dem.',
            'På macOS byts filmaskering automatiskt till säker blockering.',
          ],
          screenshotMeta: {
            alt: 'Fliken Inloggningar som döljer SSH-nycklar, AWS-uppgifter och tokens.',
            caption: 'Håll lösenord, SSH-nycklar och API-tokens osynliga för fel appar.',
            windowTitle: 'Flik 5 — Inloggningar',
          },
        },
        {
          id: 'activity',
          label: 'Aktivitet',
          screenshot: 'tab-activity',
          summary: 'Följ blockerade och tillåtna försök i realtid och bestäm med ett klick.',
          points: [
            'Upprepade händelser grupperas snyggt med en räknare du kan fälla ut.',
            'Tillåt eller blockera webbplatser direkt utan att starta om appen.',
            'Filtrera snabbt efter sökord, typ eller backend-tjänster som misslyckats.',
          ],
          screenshotMeta: {
            alt: 'Fliken Aktivitet med grupperade blockeringar och knappar för Tillåt och Neka.',
            caption: 'Lättlästa loggar med enkla knappar för Tillåt och Neka, plus läs-/skrivbeviljningar för blockerade sökvägar.',
            windowTitle: 'Flik 6 — Aktivitet',
          },
        },
        {
          id: 'launch',
          label: 'Starta',
          screenshot: 'tab-launch',
          summary: 'Styr hur appen startas — från Sandbox-It eller din vanliga appmeny.',
          points: [
            'Ange arbetsmapp och valfria startargument.',
            'Lägg till backend-tjänster som startas i exakt samma sandbox.',
            'Installera eller ta bort en genväg i din appmeny med ett klick.',
          ],
          screenshotMeta: {
            alt: 'Fliken Starta med arbetsmapp, Ollama-backend och installerad genväg.',
            caption: 'Starta från Sandbox-It eller lägg till en skyddad genväg i menyn.',
            windowTitle: 'Flik 7 — Starta',
          },
        },
      ],
    },
    step4: {
      label: 'Steg 4 av 5',
      title: 'Se vad en app försöker göra — och säg ja eller nej',
      body: 'Inga mystiska fel. När en app frågar efter en webbplats eller fil som ännu inte står på listan visas det snyggt grupperat under Aktivitet.',
      bullets: [
        'Ett klick på Tillåt eller Neka uppdaterar webbregler direkt i en aktiv session.',
        'Filregler bestäms vid start, så att tillåta en mapp erbjuder en snabb Starta om-knapp.',
        'Använd det som inlärningsläge: se vad appen verkligen behöver och stäng resten.',
      ],
      safetyTitle: 'Inbyggt kraschskydd',
      safetyBody:
        'Sandbox-It förebygger vanliga misstag: nödvändiga funktioner skyddas och om en regel råkar blockera appens egen mapp tillåts den säkert med ett tydligt meddelande.',
      shot: {
        alt: 'Fliken Aktivitet med grupperade blockerade försök och knappar.',
        caption: 'Du bestämmer vad som släpps igenom — en enkel knapp i taget.',
        windowTitle: 'Aktivitet — Livegranskning',
      },
    },
    step5: {
      label: 'Steg 5 av 5',
      title: 'Starta från Sandbox-It — eller din vanliga meny',
      body: 'När appen väl är inställd behöver du inte ens öppna Sandbox-It varje gång. Installera en genväg och starta den skyddad från din vanliga meny på Linux eller macOS.',
      bullets: [
        'Skapar en vanlig .desktop-fil på Linux/WSL2 och ett .app-paket i ~/Applications på macOS.',
        'Enkelinstansskydd: om appen redan körs oskyddat frågar Sandbox-It om den ska stoppas först.',
        'Backend-tjänster startar i samma sandbox och systemfältet håller sessionerna nära till hands.',
      ],
      shot: {
        alt: 'Fliken Starta med backend-tjänst och installerad genväg.',
        caption: 'Samma ikon, samma meny — bara tyst skyddad varje gång du öppnar den.',
        windowTitle: 'Starta — Genvägar & backends',
      },
    },
    nextTitle: 'Redo att se hur skyddet fungerar?',
    nextBody:
      'Läs vad Sandbox-It skyddar mot, dess ärliga begränsningar och vilka system som stöds.',
    nextCta: 'Utforska säkerhet & funktioner',
    skipToDownload: 'Eller gå direkt till Ladda ner',
  },
  features: {
    eyebrow: 'Säkerhet och funktioner',
    title: 'Tydligt skydd. Ärliga gränser.',
    subtitle:
      'Sandbox-It använder operativsystemets inbyggda sandbox-regler — inga tjatiga popup-rutor — och är rak med vad den kan och inte kan.',
    protectsTitle: 'Sinnesro i vardagen',
    protectsSubtitle:
      'Fyra vanliga bekymmer som försvinner när varje app bara ser det den faktiskt behöver.',
    pillars: [
      {
        title: 'Privata nycklar förblir privata',
        body: 'Håll SSH-nycklar, molnnycklar och tokenfiler prydligt dolda eller maskerade per app.',
        example: 'Exempel: en kodassistent redigerar projektet utan att någonsin se ~/.ssh eller ~/.aws.',
      },
      {
        title: 'Inga överraskande samtal hem',
        body: 'Utgående nätverk använder tydliga listor per domän och port. Öppet internet är alltid ditt val.',
        example: 'Exempel: blockera okända telemetriservrar men behåll sidan du använder.',
      },
      {
        title: 'Inga förlupna filändringar',
        body: 'Om en överentusiastisk AI-agent eller ett paket råkar vilja ändra andra filer säger systemet vänligt nej.',
        example: 'Exempel: tillåt skrivning i en enda projektmapp och skydda resten av hemmappen.',
      },
      {
        title: 'Kamera & mikrofon bara när de bjuds in',
        body: 'Kamera, mikrofon, skärm, GPU, urklipp och terminal är enkla på/av-val.',
        example: 'Exempel: låt webbläsaren surfa med kamera och mikrofon avstängda.',
      },
    ],
    honestyTitle: 'Tidig utveckling — öppen och ärlig',
    honestyBody:
      'Sandbox-It är experimentell pre-1.0-programvara. Skyddet körs via @bramvanoploo/sandbox-runtime (bubblewrap + seccomp på Linux/WSL2, Seatbelt på macOS) och är idag best-effort.',
    honestyLimits: [
      'Skyddar inte mot en komprometterad operativsystemkärna.',
      'Ersätter inte en separat lösenords- eller hemlighetshanterare.',
      'Kör inte själva Sandbox-It-fönstret i en sandbox.',
      'Regler gäller per app, inte per enskild underprocess.',
    ],
    builtInTitle: 'Allt annat som ingår',
    builtInSubtitle: 'Genomtänkt automation som tar bort manuellt underhåll.',
    highlights: [
      {
        title: '~21 500-appkatalog',
        body: 'Omedelbar igenkänning av populära Linux- och macOS-appar med rätt kategori och förval.',
      },
      {
        title: 'Skydd för lokala AI-servrar',
        body: 'Testa Ollama, LM Studio, llama.cpp, vLLM m.fl. — tillåt bara de adresser du väljer.',
      },
      {
        title: 'Kraschskydd & egna mappar',
        body: 'Viktiga funktioner skyddas, egna konfigurationsmappar hålls skrivbara och fel visas tydligt.',
      },
      {
        title: 'Egna genvägar & backends',
        body: 'Kör skyddat från din vanliga meny med hjälptjänster i samma sandbox.',
      },
      {
        title: 'Systemfält & autostart',
        body: 'Håll aktiva sessioner synliga i systemfältet (valfria appikoner) utan oavsiktliga stängningar.',
      },
      {
        title: 'Diagnostik & signerade uppdateringar',
        body: 'Inbyggda kontroller förklarar vad som saknas, med signerade uppdateringar för AppImage och macOS .app.',
      },
    ],
    diagnosticsShot: {
      alt: 'Skärmen System och diagnostik som visar status för Linux, bubblewrap, socat, skärm och ljud.',
      caption: 'System och diagnostik kontrollerar datorn och förklarar enkelt om något saknas.',
      windowTitle: 'System & Diagnostik — Kontroll',
    },
    platformsTitle: 'Plattformar som stöds',
    platformsSubtitle: 'Ett lugnt gränssnitt för Linux, WSL2 och macOS.',
    tableHeaders: {
      platform: 'Plattform',
      engine: 'Sandbox-motor',
      launchers: 'Startgenvägar',
      notes: 'Anteckningar',
    },
    platforms: [
      {
        name: 'Linux (X11 / Wayland, alla WM & DE)',
        engine: 'bubblewrap + seccomp',
        launchers: '.desktop i ~/.local/share/applications',
        notes: 'Kräver bwrap och socat; XDG-autostart stöds.',
      },
      {
        name: 'WSL2 / WSLg',
        engine: 'bubblewrap + seccomp',
        launchers: '.desktop-poster',
        notes: 'Stöder /mnt/wslg och /dev/dxg; Windows-IP krävs för AI-servrar på värden utan speglat nätverk.',
      },
      {
        name: 'macOS (Apple Silicon & Intel)',
        engine: 'Seatbelt (sandbox-exec)',
        launchers: 'Wrapper-.app i ~/Applications',
        notes: 'Universell binär; LaunchAgent-autostart; TCC och Gatekeeper gäller.',
      },
    ],
    noWindowsNote: 'Native Windows stöds ännu inte (använd WSL2 / WSLg på Windows).',
    nextTitle: 'Redo att testa Sandbox-It?',
    nextBody: 'Hämta den senaste versionen för ditt system och sandboxa din första app på ungefär en minut.',
    nextCta: 'Gå till Ladda ner',
  },
  download: {
    eyebrow: 'Ladda ner',
    title: 'Hämta Sandbox-It v{version}',
    subtitle:
      'Gratis, öppen källkod (GPL-2.0) och hämtas direkt från GitHub Releases. Välj ditt system nedan.',
    releaseBadge: 'Senaste version: v{version}',
    licenseBadge: 'GPL-2.0 Öppen källkod',
    releaseNotesLink: 'Läs versionsnyheter',
    tablistAria: 'Välj operativsystem',
    tabs: {
      linux: 'Linux',
      macos: 'macOS',
      wsl2: 'WSL2 / WSLg',
    },
    recommendedBadge: 'Rekommenderas',
    autoUpdatesNote: 'Stöder signerade automatiska uppdateringar',
    linux: {
      appImageTitle: 'AppImage (x86_64)',
      appImageBody:
        'Fungerar på nästan alla Linux-distributioner utan installation. Bästa valet för automatiska uppdateringar.',
      appImageButton: 'Ladda ner AppImage',
      appImageMeta: 'Endast x86_64 · Signerade uppdateringar',
      debTitle: 'Debian / Ubuntu (.deb)',
      debBody: 'Paket för Ubuntu, Debian, Linux Mint, Pop!_OS och liknande.',
      rpmTitle: 'Fedora / RHEL (.rpm)',
      rpmBody: 'Paket för Fedora, openSUSE och RPM-baserade distributioner.',
      x64Label: 'Ladda ner x86_64',
      arm64Label: 'Ladda ner ARM64',
      depsTitle: 'Beroenden på Linux',
      depsBody:
        'Se till att bubblewrap (bwrap) och socat är installerade. Saknas något talar System och diagnostik om det direkt.',
    },
    macos: {
      dmgTitle: 'Universell installerare (.dmg)',
      dmgBody:
        'En nedladdning för både Apple Silicon (M-serien) och Intel. Dra Sandbox-It till Program och öppna den.',
      dmgButton: 'Ladda ner universell .dmg',
      dmgMeta: 'Apple Silicon & Intel · Signerade uppdateringar',
      noteTitle: 'macOS-notering',
      noteBody:
        'Använder Apples inbyggda Seatbelt (sandbox-exec) och skapar .app-genvägar i ~/Applications. Vanliga TCC- och Gatekeeper-regler gäller.',
    },
    wsl2: {
      title: 'Köra på WSL2 / WSLg',
      body: 'Installera Linux .deb-paketet eller x86_64 AppImage i din WSL2-distribution. Stöder /mnt/wslg och /dev/dxg.',
      debX64Button: '.deb (x86_64)',
      debArm64Button: '.deb (ARM64)',
      appImageButton: 'AppImage (x86_64)',
      noteTitle: 'Ansluta till lokala AI-servrar i Windows',
      noteBody:
        'Om Ollama eller LM Studio körs i Windows istället för i WSL2 behöver du tillåta Windows-värdens IP-adress om inte speglat nätverk är aktivt.',
    },
    allAssetsLink: 'Visa alla filer och signaturer på GitHub',
    firstMinuteTitle: 'Dina första 60 sekunder',
    firstMinuteSteps: [
      {
        number: '1',
        title: 'Installera och öppna Sandbox-It',
        body: 'Starta Sandbox-It och kika i System och diagnostik om du vill kontrollera att allt är klart.',
      },
      {
        number: '2',
        title: 'Klicka på Lägg till och välj en app',
        body: 'Katalogen känner igen populära appar automatiskt och föreslår ett balanserat förval.',
      },
      {
        number: '3',
        title: 'Starta — eller lägg till en menygenväg',
        body: 'Klicka på Starta för att följa aktiviteten live, eller installera en genväg i menyn.',
      },
    ],
    linksTitle: 'Användbara länkar',
    links: {
      github: 'Källkod på GitHub',
      usage: 'Användarguide',
      architecture: 'Hur det fungerar under huven',
      runtime: 'sandbox-runtime motor',
    },
  },
};
