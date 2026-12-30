import type { Messages } from '../types';

export const de: Messages = {
  meta: {
    description:
      'Mit Sandbox-It steuerst du mit einem Klick, worauf Desktop-Apps und KI-Agenten unter Linux, WSL2 und macOS zugreifen dürfen.',
    titles: {
      home: 'Sandbox-It — Einfaches Sandboxing für Apps & KI-Agenten',
      walkthrough: 'Rundgang — Sandbox-It',
      features: 'Sicherheit & Funktionen — Sandbox-It',
      download: 'Download — Sandbox-It',
    },
  },
  common: {
    skipToContent: 'Zum Hauptinhalt springen',
    brandLabel: 'Sandbox-It Startseite',
    zoomHint: 'Zum Vergrößern klicken',
    closeLightbox: 'Vergrößerten Screenshot schließen',
    openMenu: 'Navigationsmenü öffnen',
    closeMenu: 'Navigationsmenü schließen',
    switchToLight: 'Zum hellen Design wechseln',
    switchToDark: 'Zum dunklen Design wechseln',
    languageLabel: 'Sprache',
    nextStepLabel: 'Nächster Schritt',
    backToTop: 'Nach oben',
    badgeVersion: 'v{version}',
  },
  splash: {
    ariaLabel: 'Sandbox-It wird geladen',
    caption: 'Sandbox-It wird geladen…',
    skipHint: 'Zum Überspringen beliebig klicken',
  },
  earlyDev: {
    badge: 'Frühe & aktive Entwicklung',
    splashLabel: 'Frühe & aktive Entwicklung — mit Fehlern und fehlenden Funktionen ist zu rechnen',
    bannerText:
      'Sandbox-It befindet sich in einer frühen, aktiven Entwicklungsphase. Es enthält sicherlich Fehler, Ecken und Kanten sowie fehlende Funktionen — mit Vorsicht verwenden.',
  },
  nav: {
    primaryAria: 'Hauptnavigation',
    home: 'Start',
    walkthrough: 'Rundgang',
    features: 'Funktionen',
    download: 'Download',
    downloadCta: 'Download',
  },
  footer: {
    tagline:
      'Ruhiges Ein-Klick-Sandboxing für Linux, WSL2 und macOS. Entwickelt, damit deine Dateien, Konten und Privatsphäre in deiner Hand bleiben.',
    replayIntro: 'Intro erneut abspielen',
    github: 'GitHub',
    docs: 'Dokumentation',
    engine: 'sandbox-runtime',
    license: 'GPL-2.0-Lizenz',
  },
  home: {
    badge: 'v{version} · Linux, WSL2 & macOS',
    title: 'Entscheide, was deine Apps — und KI-Agenten — erreichen dürfen.',
    subtitle:
      'Apps können ganz schön neugierig sein, und KI-Helfer gehen gern auf Wanderschaft. Sandbox-It gibt jeder App einen aufgeräumten Arbeitsbereich mit genau den Ordnern, Websites und Geräten, die du freigibst.',
    primaryCta: 'Rundgang starten',
    secondaryCta: 'v{version} laden',
    heroScreenshot: {
      alt: 'Sandbox-It Hauptfenster mit Claude Code in einer geschützten Sandbox und Live-Statusanzeige.',
      caption: 'Claude Code läuft sicher in Sandbox-It — ohne komplizierte Befehle.',
      windowTitle: 'Sandbox-It — Geschützte Sitzung',
    },
    problemEyebrow: 'Warum Sandboxing?',
    problemTitle: 'Deine Apps brauchen nicht den Schlüssel fürs ganze Haus.',
    problemSubtitle:
      'Ein Chat-Programm oder Code-Helfer braucht nur ein paar Ordner und Websites — nicht deinen gesamten Computer.',
    problems: [
      {
        number: '01',
        title: 'Alltags-Apps sind etwas zu neugierig',
        body: 'Standardmäßig dürfen die meisten Programme einen Blick in deine Dokumente, Browserprofile und gespeicherten Zugänge werfen — auch ganz ohne guten Grund.',
      },
      {
        number: '02',
        title: 'KI-Helfer sind fleißig — manchmal etwas zu fleißig',
        body: 'Coding-Agenten und KI-Tools lesen Dateien, starten Befehle und improvisieren. Ein klarer Arbeitsbereich hält deine SSH-Schlüssel, Cloud-Tokens und privaten Ordner sicher aus der Schusslinie.',
      },
      {
        number: '03',
        title: 'OS-Sandboxing liest sich sonst wie ein Handbuch',
        body: 'Dein Betriebssystem hat tolle eingebaute Schutzmauern (bubblewrap, seccomp, Seatbelt), aber die von Hand einzurichten ist niemandes Traum-Nachmittag.',
      },
    ],
    promiseEyebrow: 'Wie Sandbox-It hilft',
    promiseTitle: 'Solider Schutz in drei einfachen Schritten.',
    promiseSubtitle:
      'Sandbox-It übernimmt die knifflige Einrichtung im Hintergrund, damit jeder in weniger als einer Minute eine App sandboxen kann.',
    steps: [
      {
        number: '1',
        title: 'App auswählen',
        body: 'Wähle eine installierte App oder gib einen Befehl ein. Sandbox-It erkennt rund 21.500 bekannte Apps automatisch.',
      },
      {
        number: '2',
        title: 'Schutzstufe wählen',
        body: 'Wähle Strikt, Ausgewogen oder Offen mit einem Klick. Jede Vorlage hält die App funktionsfähig und versteckt Unnötiges.',
      },
      {
        number: '3',
        title: 'Kontrolle behalten',
        body: 'Starte wie gewohnt und sieh blockierte Versuche live. Erlaube oder verbiete alles mit einem Klick — ganz ohne Terminal.',
      },
    ],
    nextTitle: 'Möchtest du jeden Bildschirm genau sehen?',
    nextBody:
      'Der 5-Schritte-Rundgang zeigt dir, wie einfach das Hinzufügen einer App, die Wahl einer Vorlage und die Live-Kontrolle wirklich sind.',
    nextCta: 'Rundgang beginnen',
  },
  walkthrough: {
    eyebrow: 'Geführter Rundgang',
    title: 'Schritt für Schritt jede App absichern.',
    subtitle:
      'Eine Idee nach der anderen. Ohne Fachchinesisch. Alle Bilder unten sind echte Screenshots von Sandbox-It.',
    progressAria: 'Schritte im Rundgang',
    progressItems: [
      { href: '#step-add', label: '1. App' },
      { href: '#step-preset', label: '2. Vorlage' },
      { href: '#step-tabs', label: '3. 7 Tabs' },
      { href: '#step-activity', label: '4. Aktivität' },
      { href: '#step-launch', label: '5. Starten' },
    ],
    step1: {
      label: 'Schritt 1 von 5',
      title: 'Jede App in Sekunden hinzufügen',
      body: 'Klicke auf Hinzufügen, wähle eine App oder einen Befehl, und Sandbox-It trägt sinnvolle Standardwerte ein. Der eingebaute Katalog kennt rund 21.500 Linux- und macOS-Apps — bei eigenen Skripten schlägt er die passende Kategorie vor.',
      switcherAria: 'Assistenten-Beispiel wählen',
      catalogTab: 'Jede App (Katalog)',
      inferenceTab: 'KI-Agenten & lokale Modelle',
      catalogNote:
        'Erkannte Apps springen direkt zur Auswahl der Schutzstufe — ohne manuelle Regeln.',
      inferenceNote:
        'Bei KI-Agenten prüft Sandbox-It, welche lokalen Modellserver laufen (Ollama, LM Studio, llama.cpp, vLLM und mehr) und erlaubt nur deine Auswahl.',
      catalogShot: {
        alt: 'Der Sandbox-It-Assistent erkennt eine App aus dem Katalog und bietet Schutzvorlagen an.',
        caption: 'Die automatische Katalogerkennung nimmt dir das Raten ab und empfiehlt sofort eine sichere Startvorlage.',
        windowTitle: 'App hinzufügen — Katalogerkennung',
      },
      inferenceShot: {
        alt: 'Auswahl lokaler KI-Server im Sandbox-It-Assistenten mit erreichbarem Ollama.',
        caption: 'Erlaube nur die lokalen KI-Server, mit denen dieser Agent sprechen darf.',
        windowTitle: 'App hinzufügen — Lokale KI-Server',
      },
    },
    step2: {
      label: 'Schritt 2 von 5',
      title: 'Schutzstufe mit einem Klick wählen',
      body: 'Jede Kategorie bringt fertige Vorlagen mit: Strikt, Ausgewogen oder Offen. Wenn du später etwas anpasst, markiert Sandbox-It genau deine Änderungen — und du kannst sie als eigene Vorlage speichern.',
      bullets: [
        '9 App-Kategorien und 23 eingebaute Vorlagen für Browser, KI-Agenten, Chat, Medien und CLI-Tools.',
        'Speichere jede angepasste Konfiguration als wiederverwendbare eigene Vorlage.',
        'Die Übersicht zeigt dir jederzeit verständlich, was aktuell erlaubt ist.',
      ],
      shot: {
        alt: 'Übersichts-Tab für Google Chrome mit Schutzvorlagen, Hinweis Angepasst und eigenen Vorlagen.',
        caption: 'Google Chrome Übersicht: Einmal eine Vorlage wählen oder anpassen und speichern.',
        windowTitle: 'Übersicht — Schutzvorlagen',
      },
    },
    step3: {
      label: 'Schritt 3 von 5',
      title: 'Alle 7 Einstellungs-Tabs entdecken',
      body: 'Klicke auf einen Tab, um zu sehen, was darin steckt. Jeder Tab regelt einen klaren Bereich der Sandbox — statt einer riesigen unübersichtlichen Einstellungsseite.',
      appHeaderName: 'Claude Code',
      appHeaderSub: 'ai-agent · Local Coding-Vorlage',
      protectedBadge: 'Geschützt',
      tablistAria: 'Sandbox-It Einstellungs-Tabs',
      expertNoteTitle: 'Einsteigerfreundlich als Standard — Expertenmodus bei Bedarf',
      expertNoteBody:
        'Jede App hat einen Schalter für den Expertenmodus (standardmäßig aus). Aktiviere ihn nur für fortgeschrittene Optionen wie Geräteknoten, lokale Ports, Unix-Sockets oder macOS Mach lookup.',
      tabs: [
        {
          id: 'overview',
          label: 'Übersicht',
          screenshot: 'tab-overview',
          summary: 'Ein ruhiger Überblick über alle Rechte der App samt Ein-Klick-Vorlagen.',
          points: [
            'Sieh freigegebene Ordner, Websites und Hardware auf einen Blick.',
            'Wechsle mit einem Klick zwischen eingebauten und eigenen Vorlagen.',
            'Erkenne sofort, wenn eine Vorlage verändert wurde oder Aufmerksamkeit braucht.',
          ],
          screenshotMeta: {
            alt: 'Sandbox-It Übersicht mit Zusammenfassung und Schutzvorlagen.',
            caption: 'Die Übersicht bündelt alle Rechte und Vorlagen an einem ruhigen Ort.',
            windowTitle: 'Tab 1 — Übersicht',
          },
        },
        {
          id: 'files',
          label: 'Dateien & Ordner',
          screenshot: 'tab-files',
          summary: 'Lege fest, welche Ordner die App lesen oder beschreiben darf.',
          points: [
            'Erlaube nur die wirklich nötigen Ordner, etwa ein Projekt oder Downloads.',
            'Halte sensible Ordner tabu, damit keine versehentlichen Änderungen passieren.',
            'Der eigene Konfigurationsordner der App bleibt automatisch vor Sperren geschützt.',
          ],
          screenshotMeta: {
            alt: 'Tab Dateien und Ordner mit erlaubten Schreibordnern und gesperrten Pfaden.',
            caption: 'Beschränke Dateizugriffe auf einzelne Ordner statt auf dein gesamtes Home-Verzeichnis.',
            windowTitle: 'Tab 2 — Dateien & Ordner',
          },
        },
        {
          id: 'network',
          label: 'Netzwerk',
          screenshot: 'tab-network',
          summary: 'Bestimme genau, welche Websites, Adressen und Ports die App erreichen darf.',
          points: [
            'Erlaube Domains, Wildcards, IPv4/IPv6-Regeln oder exakte host:port-Einträge.',
            'Offenes Internet ist immer eine bewusste Wahl — niemals ein versteckter Platzhalter.',
            'Bei KI-Agenten findest du hier direkt die Karte für lokale Inference-Server.',
          ],
          screenshotMeta: {
            alt: 'Tab Netzwerk mit erlaubten Domains und lokalen KI-Servern.',
            caption: 'Erlaube nur die Websites und Modellserver, die eine App wirklich braucht.',
            windowTitle: 'Tab 3 — Netzwerk',
          },
        },
        {
          id: 'hardware',
          label: 'Hardware & Geräte',
          screenshot: 'tab-hardware',
          summary: 'Schalte Bildschirm, GPU, Mikrofon, Kamera, Zwischenablage und Terminal einfach ein oder aus.',
          points: [
            'Halte Webcam und Mikrofon gesperrt, bis du sie für einen Anruf brauchst.',
            'Unverzichtbare Funktionen sind sanft gesperrt, damit die App nicht abstürzt.',
            'Unter macOS findest du hier Seatbelt-Optionen wie Apple Events und Prozesssignale.',
          ],
          screenshotMeta: {
            alt: 'Tab Hardware und Geräte mit gesperrter Anzeige-Option sowie Audio-, Kamera- und Zwischenablage-Schaltern.',
            caption: 'Klare Schalter für Bildschirm, Ton, Kamera, GPU und Zwischenablage.',
            windowTitle: 'Tab 4 — Hardware & Geräte',
          },
        },
        {
          id: 'credentials',
          label: 'Zugangsdaten',
          screenshot: 'tab-credentials',
          summary: 'Halte geheime Schlüssel, Login-Dateien und Tokens sauber außer Sichtweite.',
          points: [
            'Blockiere oder maskiere Ordner wie ~/.ssh, ~/.aws und Token-Dateien je App.',
            'Halte geheime Umgebungsvariablen von Apps fern, die sie nicht brauchen.',
            'Unter macOS wird Dateimaskierung automatisch sicher zu einer Sperre.',
          ],
          screenshotMeta: {
            alt: 'Tab Zugangsdaten, der SSH-Schlüssel, AWS-Daten und geheime Variablen verbirgt.',
            caption: 'Halte Passwörter, SSH-Schlüssel und API-Tokens für unbefugte Apps unsichtbar.',
            windowTitle: 'Tab 5 — Zugangsdaten',
          },
        },
        {
          id: 'activity',
          label: 'Aktivität',
          screenshot: 'tab-activity',
          summary: 'Beobachte jeden blockierten oder erlaubten Zugriff live und entscheide per Klick.',
          points: [
            'Wiederholte Ereignisse werden sauber mit einem aufklappbaren Zähler gebündelt.',
            'Erlaube oder blockiere Websites sofort, ohne die App neu zu starten.',
            'Filtere schnell nach Stichwort, Typ oder fehlgeschlagenen Backends.',
          ],
          screenshotMeta: {
            alt: 'Tab Aktivität mit gebündelten blockierten Zugriffen und Erlauben-/Blockieren-Knöpfen.',
            caption: 'Verständliche Protokolle mit Ein-Klick-Steuerung für Erlauben und Blockieren sowie Lese-/Schreib-Zugriffen für blockierte Pfade.',
            windowTitle: 'Tab 6 — Aktivität',
          },
        },
        {
          id: 'launch',
          label: 'Starten',
          screenshot: 'tab-launch',
          summary: 'Steuere, wie die App startet — aus Sandbox-It oder direkt aus deinem App-Menü.',
          points: [
            'Setze Arbeitsordner und optionale Startargumente.',
            'Definiere zugehörige Backend-Dienste, die in genau derselben Sandbox starten.',
            'Installiere oder entferne mit einem Klick einen nativen Menü-Starter.',
          ],
          screenshotMeta: {
            alt: 'Tab Starten mit Arbeitsordner, Ollama-Backend und installiertem Menü-Starter.',
            caption: 'Starte aus Sandbox-It oder ergänze eine geschützte Verknüpfung im normalen App-Menü.',
            windowTitle: 'Tab 7 — Starten',
          },
        },
      ],
    },
    step4: {
      label: 'Schritt 4 von 5',
      title: 'Sieh, was eine App versucht — und sag Ja oder Nein',
      body: 'Keine rätselhaften Fehler. Wenn eine laufende App eine Website oder Datei anfragt, die noch nicht auf ihrer Liste steht, erscheint sie sauber gebündelt im Tab Aktivität.',
      bullets: [
        'Ein Klick auf Erlauben oder Blockieren ändert Website-Regeln sofort im laufenden Betrieb.',
        'Dateiregeln gelten ab dem Start — beim Freigeben eines Ordners genügt ein Klick auf Neustart.',
        'Nutze es als Lernmodus: beobachte den echten Bedarf und schließe alles andere ab.',
      ],
      safetyTitle: 'Eingebauter Absturzschutz',
      safetyBody:
        'Sandbox-It verhindert typische Fehlsperren: notwendige Rechte werden geschützt oder gewarnt, und wenn eine Regel den eigenen App-Ordner sperrt, wird dieser sicher freigegeben und klar gemeldet.',
      shot: {
        alt: 'Tab Aktivität mit gebündelten Sperren und direkten Schaltflächen.',
        caption: 'Du entscheidest, was durchkommt — mit einem einfachen Klick.',
        windowTitle: 'Aktivität — Live-Prüfung mit einem Klick',
      },
    },
    step5: {
      label: 'Schritt 5 von 5',
      title: 'Starten aus Sandbox-It — oder deinem normalen App-Menü',
      body: 'Einmal eingerichtet, musst du Sandbox-It nicht jedes Mal öffnen. Installiere einen nativen Starter und öffne die App geschützt aus deinem gewohnten Menü unter Linux oder macOS.',
      bullets: [
        'Erstellt eine standardmäßige .desktop-Datei unter Linux/WSL2 und ein Wrapper-.app-Bundle in ~/Applications unter macOS.',
        'Einzelinstanz-Schutz: Läuft die App bereits ungeschützt, bietet Sandbox-It an, sie zuerst zu beenden.',
        'Zugehörige Backends laufen in derselben Sandbox, und das Tray-Symbol hält aktive Sitzungen griffbereit.',
      ],
      shot: {
        alt: 'Tab Starten mit Backend-Dienst und installiertem Desktop-Starter.',
        caption: 'Gleiches Symbol, gleiches Menü — nur bei jedem Start automatisch geschützt.',
        windowTitle: 'Starten — Menü-Starter & Backends',
      },
    },
    nextTitle: 'Bereit für den Blick auf Sicherheit & Grenzen?',
    nextBody:
      'Sieh dir an, wovor Sandbox-It schützt, was es ehrlich nicht verspricht und welche Systeme unterstützt werden.',
    nextCta: 'Sicherheit & Funktionen ansehen',
    skipToDownload: 'Oder direkt zum Download',
  },
  features: {
    eyebrow: 'Sicherheit & Funktionen',
    title: 'Klarer Schutz. Ehrliche Grenzen.',
    subtitle:
      'Sandbox-It nutzt die eingebauten Sandbox-Regeln deines Betriebssystems — ohne nervige Pop-ups — und bleibt offen dabei, was es kann und was nicht.',
    protectsTitle: 'Entspannte Sicherheit im Alltag',
    protectsSubtitle:
      'Vier typische Sorgen, die sich erledigen, sobald jede App nur sieht, was sie wirklich braucht.',
    pillars: [
      {
        title: 'Private Schlüssel bleiben privat',
        body: 'Halte SSH-Schlüssel, Cloud-Daten und Token-Dateien je App sauber verborgen oder maskiert.',
        example: 'Beispiel: Ein Code-Helfer bearbeitet dein Projekt, ohne ~/.ssh oder ~/.aws je zu sehen.',
      },
      {
        title: 'Kein überraschendes Nach-Hause-Telefonieren',
        body: 'Ausgehender Netzwerkverkehr folgt klaren Freigabelisten nach Domain und Port. Offenes Internet ist immer deine Wahl.',
        example: 'Beispiel: Blockiere unbekannte Telemetrie-Server, während deine gewünschte Seite funktioniert.',
      },
      {
        title: 'Keine verirrten Dateiänderungen',
        body: 'Wenn ein übereifriger KI-Agent oder ein freches Paket andere Dateien ändern will, sagt das System freundlich Nein.',
        example: 'Beispiel: Erlaube Schreiben in einen Projektordner, während der Rest deines Home-Ordners geschützt bleibt.',
      },
      {
        title: 'Kamera & Mikro nur auf Einladung',
        body: 'Kamera, Mikrofon, Bildschirm, GPU, Zwischenablage und Terminal sind einfache An/Aus-Schalter.',
        example: 'Beispiel: Nutze deinen Browser im Web, während Kamera und Mikrofon ausgeschaltet bleiben.',
      },
    ],
    honestyTitle: 'Frühe Entwicklung — bewusst transparent',
    honestyBody:
      'Sandbox-It ist experimentelle Pre-1.0-Software. Die Durchsetzung nutzt @bramvanoploo/sandbox-runtime (bubblewrap + seccomp unter Linux/WSL2, Seatbelt unter macOS) und ist derzeit Best-Effort, keine gehärtete Hochsicherheitsgrenze.',
    honestyLimits: [
      'Schützt nicht vor einem kompromittierten Betriebssystem-Kernel.',
      'Ersetzt keinen dedizierten Passwort- oder Secret-Manager.',
      'Isoliert das Sandbox-It-Fenster selbst nicht in einer Sandbox.',
      'Regeln gelten pro App, nicht pro einzelnem Kindprozess innerhalb der App.',
    ],
    builtInTitle: 'Was außerdem eingebaut ist',
    builtInSubtitle: 'Durchdachte Automatisierung, die dir tägliche Handarbeit abnimmt.',
    highlights: [
      {
        title: '~21.500-App-Katalog',
        body: 'Sofortige Erkennung beliebter Linux- und macOS-Apps samt passender Kategorie und Startvorlage.',
      },
      {
        title: 'Schutz für lokale KI-Server',
        body: 'Prüfe Ollama, LM Studio, llama.cpp, vLLM und mehr — erlaube nur deine ausgewählten lokalen Endpunkte.',
      },
      {
        title: 'Absturzschutz & eigene Ordner',
        body: 'Wichtige Rechte werden geschützt, eigene App-Ordner bleiben beschreibbar und Fehler werden klar gemeldet.',
      },
      {
        title: 'Native Starter & Backends',
        body: 'Starte geschützt aus dem normalen Menü, inklusive Hilfsdiensten in exakt derselben Sandbox.',
      },
      {
        title: 'System-Tray & Autostart',
        body: 'Behalte aktive Sitzungen im Blick (optional mit App-Symbolen) und schütze laufende Apps vor versehentlichem Beenden.',
      },
      {
        title: 'Diagnose & signierte Updates',
        body: 'Eingebaute Systemprüfungen erklären fehlende Pakete verständlich — mit signierten Auto-Updates für AppImage und macOS .app.',
      },
    ],
    diagnosticsShot: {
      alt: 'Ansicht System & Diagnose mit Status zu Linux, bubblewrap, socat, Displayserver und Audio.',
      caption: 'System & Diagnose prüft deinen Rechner einmalig und erklärt fehlende Teile verständlich.',
      windowTitle: 'System & Diagnose — Systemprüfung',
    },
    platformsTitle: 'Unterstützte Plattformen',
    platformsSubtitle: 'Eine ruhige Oberfläche für Linux, WSL2 und macOS.',
    tableHeaders: {
      platform: 'Plattform',
      engine: 'Sandbox-Engine',
      launchers: 'Native Starter',
      notes: 'Hinweise',
    },
    platforms: [
      {
        name: 'Linux (X11 / Wayland, alle WMs & DEs)',
        engine: 'bubblewrap + seccomp',
        launchers: '.desktop in ~/.local/share/applications',
        notes: 'Benötigt bwrap und socat; XDG-Autostart unterstützt.',
      },
      {
        name: 'WSL2 / WSLg',
        engine: 'bubblewrap + seccomp',
        launchers: '.desktop-Einträge',
        notes: 'Unterstützt /mnt/wslg und /dev/dxg; Host-KI-Server benötigen die Windows-IP ohne Mirrored Networking.',
      },
      {
        name: 'macOS (Apple Silicon & Intel)',
        engine: 'Seatbelt (sandbox-exec)',
        launchers: 'Wrapper-.app in ~/Applications',
        notes: 'Universal Binary; LaunchAgent-Autostart; TCC und Gatekeeper gelten für Wrapper-Apps.',
      },
    ],
    noWindowsNote: 'Natives Windows wird derzeit nicht unterstützt (nutze WSL2 / WSLg unter Windows).',
    nextTitle: 'Bereit, Sandbox-It auszuprobieren?',
    nextBody: 'Lade die aktuelle Version für dein System und sandboxe deine erste App in etwa einer Minute.',
    nextCta: 'Zum Download',
  },
  download: {
    eyebrow: 'Download',
    title: 'Sandbox-It v{version} herunterladen',
    subtitle:
      'Kostenlos, Open Source (GPL-2.0) und direkt über GitHub Releases bereitgestellt. Wähle dein System unten aus.',
    releaseBadge: 'Aktuelle Version: v{version}',
    licenseBadge: 'GPL-2.0 Open Source',
    releaseNotesLink: 'Release Notes lesen',
    tablistAria: 'Betriebssystem wählen',
    tabs: {
      linux: 'Linux',
      macos: 'macOS',
      wsl2: 'WSL2 / WSLg',
    },
    recommendedBadge: 'Empfohlen',
    autoUpdatesNote: 'Unterstützt signierte automatische Updates',
    linux: {
      appImageTitle: 'AppImage (x86_64)',
      appImageBody:
        'Läuft auf fast jeder Linux-Distribution ohne Installation. Beste Wahl für automatische Updates direkt in der App.',
      appImageButton: 'AppImage laden',
      appImageMeta: 'Nur x86_64 · Signierte Auto-Updates',
      debTitle: 'Debian / Ubuntu (.deb)',
      debBody: 'Natives Paket für Ubuntu, Debian, Linux Mint, Pop!_OS und Derivate.',
      rpmTitle: 'Fedora / RHEL (.rpm)',
      rpmBody: 'Natives Paket für Fedora, openSUSE und RPM-basierte Distributionen.',
      x64Label: 'x86_64 laden',
      arm64Label: 'ARM64 laden',
      depsTitle: 'Linux-Abhängigkeiten',
      depsBody:
        'Stelle sicher, dass bubblewrap (bwrap) und socat installiert sind. Falls etwas fehlt, zeigt System & Diagnose es sofort an.',
    },
    macos: {
      dmgTitle: 'Universal-Installer (.dmg)',
      dmgBody:
        'Ein Download für Apple Silicon (M-Serie) und Intel-Macs. Ziehe Sandbox-It in den Programme-Ordner und starte es.',
      dmgButton: 'Universal .dmg laden',
      dmgMeta: 'Apple Silicon & Intel · Signierte Auto-Updates',
      noteTitle: 'Hinweis für macOS',
      noteBody:
        'Nutzt Apples eingebautes Seatbelt (sandbox-exec) und erstellt Wrapper-.app-Starter in ~/Applications. Normale macOS-Datenschutzabfragen (TCC) und Gatekeeper gelten für Wrapper-Apps.',
    },
    wsl2: {
      title: 'Einsatz unter WSL2 / WSLg',
      body: 'Installiere das Linux-.deb-Paket oder das x86_64-AppImage in deiner WSL2-Distribution. Sandbox-It unterstützt /mnt/wslg für Desktop-Apps und /dev/dxg für GPU-Beschleunigung.',
      debX64Button: '.deb (x86_64)',
      debArm64Button: '.deb (ARM64)',
      appImageButton: 'AppImage (x86_64)',
      noteTitle: 'Lokale KI-Server unter Windows verbinden',
      noteBody:
        'Wenn Ollama oder LM Studio auf Windows statt in WSL2 läuft, erlaube die Windows-Host-IP, sofern kein Mirrored Networking aktiv ist.',
    },
    allAssetsLink: 'Alle Dateien & Signaturen auf GitHub ansehen',
    firstMinuteTitle: 'Deine ersten 60 Sekunden',
    firstMinuteSteps: [
      {
        number: '1',
        title: 'Installieren & öffnen',
        body: 'Starte Sandbox-It und wirf bei Bedarf einen Blick in System & Diagnose, ob alles bereit ist.',
      },
      {
        number: '2',
        title: 'Auf Hinzufügen klicken & App wählen',
        body: 'Der Katalog erkennt bekannte Apps automatisch und schlägt per Klick eine ausgewogene Vorlage vor.',
      },
      {
        number: '3',
        title: 'Starten — oder Menü-Starter anlegen',
        body: 'Klicke auf Starten, um live zuzusehen, oder installiere eine Verknüpfung für dein normales App-Menü.',
      },
    ],
    linksTitle: 'Hilfreiche Links',
    links: {
      github: 'Quellcode auf GitHub',
      usage: 'Benutzerhandbuch',
      architecture: 'So funktioniert es intern',
      runtime: 'sandbox-runtime Engine',
    },
  },
};
