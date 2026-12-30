import type { Messages } from '../types';

export const nl: Messages = {
  meta: {
    description:
      'Met Sandbox-It bepaal je met één klik wat desktop-apps en AI-agents wel en niet mogen gebruiken op Linux, WSL2 en macOS.',
    titles: {
      home: 'Sandbox-It — Eenvoudige sandboxing voor apps & AI-agents',
      walkthrough: 'Rondleiding — Sandbox-It',
      features: 'Veiligheid & functies — Sandbox-It',
      download: 'Downloaden — Sandbox-It',
    },
  },
  common: {
    skipToContent: 'Ga naar hoofdinhoud',
    brandLabel: 'Sandbox-It startpagina',
    zoomHint: 'Klik om te vergroten',
    closeLightbox: 'Vergrote schermafbeelding sluiten',
    openMenu: 'Navigatiemenu openen',
    closeMenu: 'Navigatiemenu sluiten',
    switchToLight: 'Schakel naar licht thema',
    switchToDark: 'Schakel naar donker thema',
    languageLabel: 'Taal',
    nextStepLabel: 'Volgende stap',
    backToTop: 'Terug naar boven',
    badgeVersion: 'v{version}',
  },
  splash: {
    ariaLabel: 'Sandbox-It wordt geladen',
    caption: 'Sandbox-It laden…',
    skipHint: 'Klik ergens om over te slaan',
  },
  earlyDev: {
    badge: 'Vroege & actieve ontwikkeling',
    splashLabel: 'Vroege & actieve ontwikkeling — verwacht bugs en ontbrekende functies',
    bannerText:
      'Sandbox-It verkeert in een vroege, actieve ontwikkelingsfase. De app bevat zeker bugs, ruwe kantjes en ontbrekende functionaliteit — gebruik met zorg.',
  },
  nav: {
    primaryAria: 'Hoofdnavigatie',
    home: 'Home',
    walkthrough: 'Rondleiding',
    features: 'Functies',
    download: 'Downloaden',
    downloadCta: 'Downloaden',
  },
  footer: {
    tagline:
      'Rustige app-sandboxing met één klik voor Linux, WSL2 en macOS. Gemaakt om je bestanden, accounts en privacy in eigen hand te houden.',
    replayIntro: 'Intro opnieuw afspelen',
    github: 'GitHub',
    docs: 'Documentatie',
    engine: 'sandbox-runtime',
    license: 'GPL-2.0-licentie',
  },
  home: {
    badge: 'v{version} · Linux, WSL2 & macOS',
    title: 'Bepaal waar je apps — en AI-agents — bij mogen.',
    subtitle:
      'Apps kunnen nogal nieuwsgierig zijn, en AI-hulpjes dwalen graag af. Sandbox-It geeft elke app een nette werkruimte met alleen de mappen, websites en apparaten die jij goedkeurt.',
    primaryCta: 'Volg de rondleiding',
    secondaryCta: 'Download v{version}',
    heroScreenshot: {
      alt: 'Hoofdvenster van Sandbox-It waarin Claude Code veilig in een sandbox draait met een live statuslabel.',
      caption: 'Claude Code draait veilig in Sandbox-It — zonder ingewikkelde commando’s.',
      windowTitle: 'Sandbox-It — Beschermde sessie',
    },
    problemEyebrow: 'Waarom sandboxen?',
    problemTitle: 'Je apps hebben de sleutels van het hele huis niet nodig.',
    problemSubtitle:
      'Een chat-app of code-assistent heeft maar een paar mappen en sites nodig — niet je hele computer.',
    problems: [
      {
        number: '01',
        title: 'Gewone apps zijn net iets te nieuwsgierig',
        body: 'Standaard kunnen de meeste programma’s meekijken in je documenten, browserprofielen en opgeslagen logins — ook als ze daar niets te zoeken hebben.',
      },
      {
        number: '02',
        title: 'AI-hulpjes zijn enthousiast — soms te enthousiast',
        body: 'Code-agents en AI-tools lezen bestanden, draaien commando’s en improviseren. Een duidelijke werkruimte houdt je SSH-sleutels, cloudsleutels en persoonlijke mappen buiten schot.',
      },
      {
        number: '03',
        title: 'Zelf sandboxen vraagt meestal een handleiding',
        body: 'Je besturingssysteem heeft prima ingebouwde muren (bubblewrap, seccomp, Seatbelt), maar die met de hand instellen is niet ieders idee van een leuke middag.',
      },
    ],
    promiseEyebrow: 'Hoe Sandbox-It helpt',
    promiseTitle: 'Solide bescherming in drie simpele stappen.',
    promiseSubtitle:
      'Sandbox-It regelt het lastige werk op de achtergrond, zodat iedereen binnen een minuut een app kan sandboxen.',
    steps: [
      {
        number: '1',
        title: 'Kies een app',
        body: 'Selecteer een geïnstalleerde app of typ een commando. Sandbox-It herkent ongeveer 21.500 bekende apps helemaal automatisch.',
      },
      {
        number: '2',
        title: 'Kies een beschermingsniveau',
        body: 'Kies Strikt, Gebalanceerd of Open met één klik. Elke preset houdt de app werkend en verbergt wat hij niet nodig heeft.',
      },
      {
        number: '3',
        title: 'Houd de controle',
        body: 'Start zoals je gewend bent en zie live wat wordt geblokkeerd. Sta iets toe of blokkeer het met één klik — zonder terminal.',
      },
    ],
    nextTitle: 'Elk scherm van dichtbij bekijken?',
    nextBody:
      'Volg de rondleiding van 5 stappen om te zien hoe makkelijk het is om een app toe te voegen, een preset te kiezen en live activiteit te beoordelen.',
    nextCta: 'Start de rondleiding',
  },
  walkthrough: {
    eyebrow: 'Begeleide rondleiding',
    title: 'Stap voor stap elke app in een sandbox.',
    subtitle:
      'Eén idee tegelijk. Zonder vakjargon. Alles hieronder gebruikt echte schermafbeeldingen van Sandbox-It.',
    progressAria: 'Stappen van de rondleiding',
    progressItems: [
      { href: '#step-add', label: '1. App' },
      { href: '#step-preset', label: '2. Preset' },
      { href: '#step-tabs', label: '3. 7 tabbladen' },
      { href: '#step-activity', label: '4. Activiteit' },
      { href: '#step-launch', label: '5. Starten' },
    ],
    step1: {
      label: 'Stap 1 van 5',
      title: 'Voeg elke app in seconden toe',
      body: 'Klik op Toevoegen, kies een app of commando, en Sandbox-It vult de slimme standaardinstellingen voor je in. De ingebouwde catalogus kent zo’n 21.500 Linux- en macOS-apps — en bij een nieuw script raadt hij rustig de juiste categorie.',
      switcherAria: 'Kies wizard-voorbeeld',
      catalogTab: 'Elke app (Catalogus)',
      inferenceTab: 'AI-agents & lokale modellen',
      catalogNote:
        'Herkende apps springen meteen door naar het kiezen van een beschermingsniveau — zonder handmatige regels.',
      inferenceNote:
        'Bij AI-agents controleert Sandbox-It welke lokale modelservers je draait (Ollama, LM Studio, llama.cpp, vLLM en meer) en staat alleen de gekozen servers toe.',
      catalogShot: {
        alt: 'Wizard voor app toevoegen in Sandbox-It herkent een app uit de catalogus en stelt beschermingspresets voor.',
        caption: 'Automatische herkenning uit de catalogus haalt giswerk weg en beveelt direct een veilige startpreset aan.',
        windowTitle: 'App toevoegen — Catalogusherkenning',
      },
      inferenceShot: {
        alt: 'Inference-serverstap in de wizard van Sandbox-It met Ollama bereikbaar en een hint voor LM Studio.',
        caption: 'Kies alleen de lokale AI-servers waarmee deze agent mag praten.',
        windowTitle: 'App toevoegen — Lokale AI-servers',
      },
    },
    step2: {
      label: 'Stap 2 van 5',
      title: 'Kies met één klik een beschermingsniveau',
      body: 'Elke categorie heeft kant-en-klare presets met het label Strikt, Gebalanceerd of Open. Pas je later iets aan, dan laat Sandbox-It precies zien wat je hebt gewijzigd — en kun je dat opslaan als eigen preset.',
      bullets: [
        '9 app-categorieën en 23 ingebouwde presets voor browsers, AI-agents, chat-apps, mediatools en CLI-tools.',
        'Sla elke aangepaste configuratie op als herbruikbare eigen preset voor die categorie of voor alle apps.',
        'Het tabblad Overzicht toont altijd in gewone taal wat er op dit moment is toegestaan.',
      ],
      shot: {
        alt: 'Tabblad Overzicht voor Google Chrome met beschermingspresets, label Aangepast en eigen presets.',
        caption: 'Google Chrome Overzicht: kies één keer een preset of pas iets aan en sla het op.',
        windowTitle: 'Overzicht — Beschermingspresets',
      },
    },
    step3: {
      label: 'Stap 3 van 5',
      title: 'Ontdek alle 7 instellingstabbladen',
      body: 'Klik op een tabblad om te zien wat erin zit. Elk tabblad regelt één duidelijk onderdeel van de sandbox, zodat je nooit door een enorme muur aan instellingen hoeft te spitten.',
      appHeaderName: 'Claude Code',
      appHeaderSub: 'ai-agent · Local Coding-preset',
      protectedBadge: 'Beschermd',
      tablistAria: 'Instellingstabbladen van Sandbox-It',
      expertNoteTitle: 'Eenvoudig voor beginners — Expertmodus als je dat wilt',
      expertNoteBody:
        'Elke app heeft een Expertmodus-schakelaar die standaard uit staat. Zet hem alleen aan voor geavanceerde opties zoals apparaatnodes, lokale poorten, Unix-sockets of macOS Mach lookup.',
      tabs: [
        {
          id: 'overview',
          label: 'Overzicht',
          screenshot: 'tab-overview',
          summary: 'Een rustig overzicht van wat deze app mag aanraken, plus presets met één klik.',
          points: [
            'Bekijk toegestane mappen, websites en hardware in één oogopslag.',
            'Wissel met één klik tussen ingebouwde en opgeslagen eigen presets.',
            'Zie direct wanneer een preset is gewijzigd of aandacht nodig heeft.',
          ],
          screenshotMeta: {
            alt: 'Tabblad Overzicht van Sandbox-It met samenvattingskaarten en beschermingspresets.',
            caption: 'Overzicht brengt de hele samenvatting en alle presets samen op één rustige plek.',
            windowTitle: 'Tabblad 1 — Overzicht',
          },
        },
        {
          id: 'files',
          label: 'Bestanden & mappen',
          screenshot: 'tab-files',
          summary: 'Bepaal welke mappen de app mag lezen of waarin hij bestanden mag opslaan.',
          points: [
            'Geef alleen toegang tot nodige mappen, zoals één projectmap of Downloads.',
            'Houd gevoelige mappen verboden terrein zodat er niets per ongeluk wordt aangepast.',
            'De eigen configuratiemap van de app blijft automatisch beschermd tegen foutieve blokkades.',
          ],
          screenshotMeta: {
            alt: 'Tabblad Bestanden en mappen met toegestane schrijfmappen en geblokkeerde paden.',
            caption: 'Beperk bestandstoegang tot specifieke mappen in plaats van je hele thuismap.',
            windowTitle: 'Tabblad 2 — Bestanden & mappen',
          },
        },
        {
          id: 'network',
          label: 'Netwerk',
          screenshot: 'tab-network',
          summary: 'Kies precies met welke websites, adressen en poorten de app verbinding mag maken.',
          points: [
            'Sta specifieke domeinen, wildcards, IPv4/IPv6-regels of exacte host:poort-combinaties toe.',
            'Open internet is altijd een bewuste keuze — nooit een verborgen wildcard.',
            'AI-agentprofielen tonen hier direct de kaart voor lokale Inference-servers.',
          ],
          screenshotMeta: {
            alt: 'Tabblad Netwerk met toegestane domeinen en instellingen voor lokale AI-servers.',
            caption: 'Sta alleen de websites en modelservers toe die een app echt nodig heeft.',
            windowTitle: 'Tabblad 3 — Netwerk',
          },
        },
        {
          id: 'hardware',
          label: 'Hardware & apparaten',
          screenshot: 'tab-hardware',
          summary: 'Zet scherm, GPU, microfoon, camera, klembord en terminaltoegang eenvoudig aan of uit.',
          points: [
            'Houd webcam en microfoon geblokkeerd totdat je ze echt nodig hebt voor een gesprek.',
            'Functies die een app nodig heeft om überhaupt te starten zijn veilig vergrendeld.',
            'Op macOS verschijnen hier ook Seatbelt-opties zoals Apple Events en processignalen.',
          ],
          screenshotMeta: {
            alt: 'Tabblad Hardware en apparaten met vergrendelde schermtoegang en schakelaars voor audio, camera en klembord.',
            caption: 'Duidelijke schakelaars voor scherm, geluid, camera, GPU en klembord.',
            windowTitle: 'Tabblad 4 — Hardware & apparaten',
          },
        },
        {
          id: 'credentials',
          label: 'Inloggegevens',
          screenshot: 'tab-credentials',
          summary: 'Houd je geheime sleutels, loginbestanden en omgevingstokens netjes buiten beeld.',
          points: [
            'Blokkeer of maskeer mappen zoals ~/.ssh, ~/.aws en tokenbestanden per applicatie.',
            'Houd geheime omgevingsvariabelen weg bij apps die ze niet nodig hebben.',
            'Op macOS schakelt het maskeren van bestanden automatisch veilig over op blokkeren.',
          ],
          screenshotMeta: {
            alt: 'Tabblad Inloggegevens waarin SSH-sleutels, AWS-gegevens en tokens worden verborgen.',
            caption: 'Houd wachtwoorden, SSH-sleutels en API-tokens onzichtbaar voor apps die ze niet nodig hebben.',
            windowTitle: 'Tabblad 5 — Inloggegevens',
          },
        },
        {
          id: 'activity',
          label: 'Activiteit',
          screenshot: 'tab-activity',
          summary: 'Volg elke geblokkeerde of toegestane poging live en beslis met één klik.',
          points: [
            'Herhaalde gebeurtenissen worden netjes gegroepeerd met een teller die je kunt uitklappen.',
            'Sta geblokkeerde websites direct toe of weiger ze zonder de app opnieuw te starten.',
            'Filter snel op trefwoord, soort of mislukte backend-services.',
          ],
          screenshotMeta: {
            alt: 'Tabblad Activiteit met gegroepeerde geblokkeerde pogingen en knoppen voor Toestaan en Weigeren.',
            caption: 'Leesbare activiteitenlogs met één-klik knoppen voor Toestaan en Weigeren, plus lees-/schrijftoewijzingen voor geblokkeerde paden.',
            windowTitle: 'Tabblad 6 — Activiteit',
          },
        },
        {
          id: 'launch',
          label: 'Starten',
          screenshot: 'tab-launch',
          summary: 'Bepaal hoe de app opstart — vanuit Sandbox-It of rechtstreeks vanuit je appmenu.',
          points: [
            'Stel de werkmap en eventuele extra opstartargumenten in.',
            'Geef gekoppelde backend-services op zodat ze binnen precies dezelfde sandbox draaien.',
            'Installeer of verwijder een eigen snelkoppeling voor je bureaubladmenu met één knop.',
          ],
          screenshotMeta: {
            alt: 'Tabblad Starten met werkmap, gekoppelde Ollama-backend en geïnstalleerde snelkoppeling.',
            caption: 'Start vanuit Sandbox-It of voeg een beschermde snelkoppeling toe aan je gewone appmenu.',
            windowTitle: 'Tabblad 7 — Starten',
          },
        },
      ],
    },
    step4: {
      label: 'Stap 4 van 5',
      title: 'Zie wat een app probeert — en zeg ja of nee',
      body: 'Geen vage foutmeldingen. Wanneer een actieve app een website of bestand vraagt dat nog niet op de lijst staat, verschijnt dat netjes gegroepeerd op het tabblad Activiteit.',
      bullets: [
        'Met één klik op Toestaan of Weigeren werk je website-regels live bij.',
        'Bestandsregels worden bij het starten vastgezet, dus een map toestaan biedt direct één klik op Herstarten.',
        'Gebruik het als leermodus: kijk wat een app echt vraagt en zet de rest strak dicht.',
      ],
      safetyTitle: 'Ingebouwde crashpreventie',
      safetyBody:
        'Sandbox-It voorkomt automatisch veelgemaakte fouten: onmisbare mogelijkheden worden vergrendeld of gewaarschuwd, en als een regel de eigen configuratiemap blokkeert, staat Sandbox-It die veilig toe en meldt het duidelijk.',
      shot: {
        alt: 'Tabblad Activiteit met gegroepeerde geblokkeerde pogingen en één-klik acties.',
        caption: 'Jij bepaalt wat erdoor mag — één simpele knop per keer.',
        windowTitle: 'Activiteit — Live controle met één klik',
      },
    },
    step5: {
      label: 'Stap 5 van 5',
      title: 'Start vanuit Sandbox-It — of gewoon via je appmenu',
      body: 'Zodra een app is ingesteld hoef je Sandbox-It niet eens elke keer te openen. Installeer een systeemsnelkoppeling en start hem veilig vanuit je normale menu op Linux of macOS.',
      bullets: [
        'Maakt een standaard .desktop-bestand op elke Linux-distro of WSL2, en een wrapper .app-bundel in ~/Applications op macOS.',
        'Enkelvoudige-instantiebeveiliging: draait de app al onbeschermd, dan vraagt Sandbox-It om die eerst te stoppen.',
        'Gekoppelde backends starten binnen dezelfde sandbox, en het systeemvak houdt actieve sessies onder handbereik.',
      ],
      shot: {
        alt: 'Tabblad Starten met backend-service en geïnstalleerde bureaubladsnelkoppeling.',
        caption: 'Zelfde pictogram, zelfde menu — alleen elke keer stil beschermd.',
        windowTitle: 'Starten — Snelkoppelingen & backends',
      },
    },
    nextTitle: 'Klaar om te zien hoe de beveiliging werkt?',
    nextBody:
      'Bekijk waar Sandbox-It tegen beschermt, waar het eerlijk niet voor bedoeld is en welke systemen worden ondersteund.',
    nextCta: 'Bekijk veiligheid & functies',
    skipToDownload: 'Of ga direct naar Downloaden',
  },
  features: {
    eyebrow: 'Veiligheid & functies',
    title: 'Duidelijke bescherming. Eerlijke grenzen.',
    subtitle:
      'Sandbox-It gebruikt de ingebouwde sandboxregels van je besturingssysteem — zonder zeurende pop-ups — en blijft eerlijk over wat het wel en niet kan.',
    protectsTitle: 'Rust in het dagelijks gebruik',
    protectsSubtitle:
      'Vier veelvoorkomende zorgen die verdwijnen zodra elke app alleen ziet wat hij echt nodig heeft.',
    pillars: [
      {
        title: 'Privésleutels blijven privé',
        body: 'Houd SSH-sleutels, cloudsleutels en geheime tokens per app netjes verborgen of gemaskeerd.',
        example: 'Voorbeeld: een code-assistent werkt aan je project zonder ooit ~/.ssh of ~/.aws te zien.',
      },
      {
        title: 'Geen verrassend naar huis bellen',
        body: 'Uitgaand netwerkverkeer werkt met duidelijke allowlists per domein en poort. Open internet is altijd jouw keuze.',
        example: 'Voorbeeld: blokkeer onbekende telemetrieservers terwijl je favoriete site gewoon werkt.',
      },
      {
        title: 'Geen verdwaalde bestandswijzigingen',
        body: 'Als een overenthousiaste AI-agent of vreemd pakket andere bestanden wil aanpassen, zegt het systeem vriendelijk nee.',
        example: 'Voorbeeld: geef schrijftoegang tot één projectmap terwijl de rest van je thuismap veilig blijft.',
      },
      {
        title: 'Camera & microfoon alleen op uitnodiging',
        body: 'Camera, microfoon, scherm, GPU, klembord en terminal zijn simpele aan/uit-keuzes.',
        example: 'Voorbeeld: geef je browser webtoegang terwijl camera en microfoon uit blijven.',
      },
    ],
    honestyTitle: 'Vroege ontwikkeling — eerlijk over de grenzen',
    honestyBody:
      'Sandbox-It is experimentele pre-1.0-software. De handhaving draait via @bramvanoploo/sandbox-runtime (bubblewrap + seccomp op Linux/WSL2, Seatbelt op macOS) en is vandaag de dag best-effort in plaats van een geharde hoog-risicogrens.',
    honestyLimits: [
      'Beschermt niet tegen een aangetaste kernel van het besturingssysteem.',
      'Vervangt geen aparte wachtwoord- of geheimenbeheerder.',
      'Zet het venster van Sandbox-It zelf niet in een sandbox.',
      'Regels gelden per app, niet per los kindproces binnen die app.',
    ],
    builtInTitle: 'Wat er nog meer standaard in zit',
    builtInSubtitle: 'Slimme automatisering die dagelijks onderhoud overbodig maakt.',
    highlights: [
      {
        title: 'Catalogus met ~21.500 apps',
        body: 'Directe herkenning van bekende Linux- en macOS-apps met meteen de juiste categorie en startpreset.',
      },
      {
        title: 'Beveiliging voor lokale AI-servers',
        body: 'Controleer Ollama, LM Studio, llama.cpp, vLLM en meer — sta alleen de gekozen lokale adressen toe.',
      },
      {
        title: 'Crashpreventie & eigen-mapbeveiliging',
        body: 'Noodzakelijke functies worden beschermd, eigen configuratiemappen blijven schrijfbaar en fouten worden gemeld.',
      },
      {
        title: 'Eigen snelkoppelingen & backends',
        body: 'Start beschermd vanuit je gewone menu, met hulpdiensten binnen precies dezelfde sandbox.',
      },
      {
        title: 'Systeemvak & automatisch starten',
        body: 'Houd actieve sessies zichtbaar in het systeemvak (optioneel met app-iconen) en voorkom afsluiten tijdens gebruik.',
      },
      {
        title: 'Diagnostiek & veilige updates',
        body: 'Ingebouwde controles leggen ontbrekende onderdelen rustig uit, met ondertekende updates voor AppImage en macOS .app.',
      },
    ],
    diagnosticsShot: {
      alt: 'Scherm Systeem & Diagnostiek met status van Linux, bubblewrap, socat, schermserver en audio.',
      caption: 'Systeem & Diagnostiek controleert je computer en legt ontbrekende onderdelen in gewone taal uit.',
      windowTitle: 'Systeem & Diagnostiek — Controle',
    },
    platformsTitle: 'Ondersteunde platforms',
    platformsSubtitle: 'Eén rustige interface voor Linux, WSL2 en macOS.',
    tableHeaders: {
      platform: 'Platform',
      engine: 'Sandbox-engine',
      launchers: 'Snelkoppelingen',
      notes: 'Opmerkingen',
    },
    platforms: [
      {
        name: 'Linux (X11 / Wayland, alle WM’s & DE’s)',
        engine: 'bubblewrap + seccomp',
        launchers: '.desktop in ~/.local/share/applications',
        notes: 'Vereist bwrap en socat; XDG-autostart ondersteund.',
      },
      {
        name: 'WSL2 / WSLg',
        engine: 'bubblewrap + seccomp',
        launchers: '.desktop-bestanden',
        notes: 'Ondersteunt /mnt/wslg en /dev/dxg; host-AI-servers vragen het Windows-IP tenzij mirrored networking aan staat.',
      },
      {
        name: 'macOS (Apple Silicon & Intel)',
        engine: 'Seatbelt (sandbox-exec)',
        launchers: 'Wrapper-.app in ~/Applications',
        notes: 'Universele binary; LaunchAgent-autostart; TCC en Gatekeeper gelden voor wrapper-apps.',
      },
    ],
    noWindowsNote: 'Native Windows wordt nog niet ondersteund (gebruik WSL2 / WSLg op Windows).',
    nextTitle: 'Klaar om Sandbox-It te proberen?',
    nextBody: 'Download de nieuwste versie voor jouw systeem en sandbox je eerste app in ongeveer een minuut.',
    nextCta: 'Ga naar Downloaden',
  },
  download: {
    eyebrow: 'Downloaden',
    title: 'Download Sandbox-It v{version}',
    subtitle:
      'Gratis, open-source (GPL-2.0) en rechtstreeks gebouwd via GitHub Releases. Kies hieronder je systeem.',
    releaseBadge: 'Nieuwste versie: v{version}',
    licenseBadge: 'GPL-2.0 Open Source',
    releaseNotesLink: 'Lees release notes',
    tablistAria: 'Kies je besturingssysteem',
    tabs: {
      linux: 'Linux',
      macos: 'macOS',
      wsl2: 'WSL2 / WSLg',
    },
    recommendedBadge: 'Aanbevolen',
    autoUpdatesNote: 'Ondersteunt ondertekende automatische updates',
    linux: {
      appImageTitle: 'AppImage (x86_64)',
      appImageBody:
        'Werkt op bijna elke Linux-distributie zonder installatie. De beste keuze als je automatische updates in de app wilt.',
      appImageButton: 'Download AppImage',
      appImageMeta: 'Alleen x86_64 · Ondertekende auto-updates',
      debTitle: 'Debian / Ubuntu (.deb)',
      debBody: 'Native pakket voor Ubuntu, Debian, Linux Mint, Pop!_OS en afgeleiden.',
      rpmTitle: 'Fedora / RHEL (.rpm)',
      rpmBody: 'Native pakket voor Fedora, openSUSE en op RPM gebaseerde distributies.',
      x64Label: 'Download x86_64',
      arm64Label: 'Download ARM64',
      depsTitle: 'Benodigde Linux-onderdelen',
      depsBody:
        'Zorg dat bubblewrap (bwrap) en socat zijn geïnstalleerd. Ontbreekt er iets, dan meldt Systeem & Diagnostiek dat direct.',
    },
    macos: {
      dmgTitle: 'Universeel installatiebestand (.dmg)',
      dmgBody:
        'Eén download voor zowel Apple Silicon (M-serie) als Intel-Macs. Sleep Sandbox-It naar Applications en open hem.',
      dmgButton: 'Download Universele .dmg',
      dmgMeta: 'Apple Silicon & Intel · Ondertekende auto-updates',
      noteTitle: 'Opmerking voor macOS',
      noteBody:
        'Gebruikt Apple’s ingebouwde Seatbelt (sandbox-exec) en maakt wrapper-.app snelkoppelingen in ~/Applications. De standaard macOS-privacyvragen (TCC) en Gatekeeper gelden hiervoor.',
    },
    wsl2: {
      title: 'Draaien op WSL2 / WSLg',
      body: 'Installeer het Linux .deb-pakket of de x86_64 AppImage in je WSL2-distributie. Sandbox-It werkt met /mnt/wslg voor grafische apps en /dev/dxg voor GPU-versnelling.',
      debX64Button: '.deb (x86_64)',
      debArm64Button: '.deb (ARM64)',
      appImageButton: 'AppImage (x86_64)',
      noteTitle: 'Verbinden met lokale AI-servers op Windows',
      noteBody:
        'Draait Ollama of LM Studio op Windows zelf in plaats van binnen WSL2? Sta dan het IP-adres van de Windows-host toe, tenzij mirrored networking actief is.',
    },
    allAssetsLink: 'Bekijk alle bestanden & handtekeningen op GitHub',
    firstMinuteTitle: 'Je eerste 60 seconden',
    firstMinuteSteps: [
      {
        number: '1',
        title: 'Installeer en open Sandbox-It',
        body: 'Start Sandbox-It en bekijk eventueel Systeem & Diagnostiek om te controleren of alles klaarstaat.',
      },
      {
        number: '2',
        title: 'Klik op Toevoegen en kies een app',
        body: 'De ingebouwde catalogus herkent bekende apps automatisch en stelt met één klik een veilige preset voor.',
      },
      {
        number: '3',
        title: 'Starten — of voeg een menusnelkoppeling toe',
        body: 'Klik op Starten om live mee te kijken, of installeer een snelkoppeling voor je gewone appmenu.',
      },
    ],
    linksTitle: 'Handige links',
    links: {
      github: 'Broncode op GitHub',
      usage: 'Gebruikshandleiding',
      architecture: 'Hoe het onder de motorkap werkt',
      runtime: 'sandbox-runtime engine',
    },
  },
};
