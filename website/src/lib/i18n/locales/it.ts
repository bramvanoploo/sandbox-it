import type { Messages } from '../types';

export const it: Messages = {
  meta: {
    description:
      'Sandbox-It ti offre un controllo semplice con un clic su ciò che possono usare le tue app e gli agenti IA su Linux, WSL2 e macOS.',
    titles: {
      home: 'Sandbox-It — Sandboxing semplice per app e agenti IA',
      walkthrough: 'Guida passo passo — Sandbox-It',
      features: 'Sicurezza e funzioni — Sandbox-It',
      download: 'Scarica — Sandbox-It',
    },
  },
  common: {
    skipToContent: 'Vai al contenuto principale',
    brandLabel: 'Home di Sandbox-It',
    zoomHint: 'Clicca per ingrandire',
    closeLightbox: 'Chiudi schermata ingrandita',
    openMenu: 'Apri menu di navigazione',
    closeMenu: 'Chiudi menu di navigazione',
    switchToLight: 'Passa al tema chiaro',
    switchToDark: 'Passa al tema scuro',
    languageLabel: 'Lingua',
    nextStepLabel: 'Passo successivo',
    backToTop: 'Torna su',
    badgeVersion: 'v{version}',
  },
  splash: {
    ariaLabel: 'Caricamento di Sandbox-It',
    caption: 'Caricamento di Sandbox-It…',
    skipHint: 'Clicca ovunque per saltare',
  },
  earlyDev: {
    badge: 'Sviluppo iniziale e attivo',
    splashLabel: 'Sviluppo iniziale e attivo — aspettati bug e funzioni mancanti',
    bannerText:
      'Sandbox-It è in sviluppo iniziale e attivo. Conterrà sicuramente bug, imperfezioni e funzionalità mancanti — usalo con cautela.',
  },
  nav: {
    primaryAria: 'Navigazione principale',
    home: 'Home',
    walkthrough: 'Guida',
    features: 'Funzioni',
    download: 'Scarica',
    downloadCta: 'Scarica',
  },
  footer: {
    tagline:
      'Sandboxing tranquillo con un clic per Linux, WSL2 e macOS. Pensato per tenere file, account e privacy nelle tue mani.',
    replayIntro: 'Rivedi intro',
    github: 'GitHub',
    docs: 'Documentazione',
    engine: 'sandbox-runtime',
    license: 'Licenza GPL-2.0',
  },
  home: {
    badge: 'v{version} · Linux, WSL2 e macOS',
    title: 'Decidi cosa possono raggiungere le tue app — e gli agenti IA.',
    subtitle:
      'Le app possono essere un po’ curiose e gli assistenti IA adorano curiosare in giro. Sandbox-It offre a ciascuna uno spazio ordinato con solo cartelle, siti e dispositivi approvati da te.',
    primaryCta: 'Segui la guida',
    secondaryCta: 'Scarica v{version}',
    heroScreenshot: {
      alt: 'Finestra principale di Sandbox-It con Claude Code in esecuzione protetta.',
      caption: 'Claude Code al sicuro dentro Sandbox-It — senza comandi da ricordare.',
      windowTitle: 'Sandbox-It — Sessione protetta',
    },
    problemEyebrow: 'Perché isolare?',
    problemTitle: 'Le tue app non hanno bisogno delle chiavi di tutta la casa.',
    problemSubtitle:
      'Un’app di chat o un assistente di codice ha bisogno solo di poche cartelle e siti — non dell’intero computer.',
    problems: [
      {
        number: '01',
        title: 'Le app di ogni giorno sono un po’ troppo curiose',
        body: 'Per impostazione predefinita, la maggior parte dei programmi può sbirciare nei tuoi documenti, profili browser e accessi salvati — anche senza motivo.',
      },
      {
        number: '02',
        title: 'Gli assistenti IA sono pieni di iniziativa — a volte troppa',
        body: 'Agenti di codice e strumenti IA leggono file, eseguono comandi e improvvisano. Uno spazio chiaro tiene chiavi SSH, token cloud e cartelle personali al sicuro.',
      },
      {
        number: '03',
        title: 'Il sandboxing di solito richiede un manuale',
        body: 'Il tuo sistema ha già ottime barriere integrate (bubblewrap, seccomp, Seatbelt), ma configurarle a mano non è l’idea di nessuno per un bel pomeriggio.',
      },
    ],
    promiseEyebrow: 'Come aiuta Sandbox-It',
    promiseTitle: 'Protezione solida in tre semplici passaggi.',
    promiseSubtitle:
      'Sandbox-It gestisce la parte complicata dietro le quinte così chiunque può isolare un’app in meno di un minuto.',
    steps: [
      {
        number: '1',
        title: 'Scegli un’app',
        body: 'Seleziona un’app installata o scrivi un comando. Sandbox-It riconosce circa 21.500 app automaticamente.',
      },
      {
        number: '2',
        title: 'Scegli un livello',
        body: 'Seleziona Rigoroso, Bilanciato o Aperto con un clic. Ogni preset lascia funzionare l’app nascondendo il superfluo.',
      },
      {
        number: '3',
        title: 'Resta al comando',
        body: 'Avvia normalmente e guarda i blocchi dal vivo. Consenti o blocca tutto con un clic — senza terminale.',
      },
    ],
    nextTitle: 'Vuoi vedere ogni schermata da vicino?',
    nextBody:
      'Segui la guida in 5 passaggi per vedere quanto è semplice aggiungere un’app, scegliere un preset e controllare l’attività.',
    nextCta: 'Inizia la guida',
  },
  walkthrough: {
    eyebrow: 'Guida passo passo',
    title: 'Come proteggere qualsiasi app, passo dopo passo.',
    subtitle:
      'Un concetto alla volta. Niente gergo tecnico. Tutte le immagini sotto sono schermate reali di Sandbox-It.',
    progressAria: 'Passaggi della guida',
    progressItems: [
      { href: '#step-add', label: '1. Aggiungi' },
      { href: '#step-preset', label: '2. Preset' },
      { href: '#step-tabs', label: '3. 7 schede' },
      { href: '#step-activity', label: '4. Attività' },
      { href: '#step-launch', label: '5. Avvio' },
    ],
    step1: {
      label: 'Passo 1 di 5',
      title: 'Aggiungi qualsiasi app in pochi secondi',
      body: 'Clicca su Aggiungi, scegli un’app o un comando e Sandbox-It imposta i valori consigliati. Il catalogo riconosce circa 21.500 app Linux e macOS — e suggerisce la categoria per i nuovi script.',
      switcherAria: 'Scegli esempio procedura guidata',
      catalogTab: 'Qualsiasi app (Catalogo)',
      inferenceTab: 'Agenti IA e modelli locali',
      catalogNote:
        'Le app riconosciute passano subito alla scelta del livello di protezione — nessuna regola manuale.',
      inferenceNote:
        'Per gli agenti IA, Sandbox-It verifica i server locali (Ollama, LM Studio, llama.cpp, vLLM e altri) e consente solo quelli selezionati.',
      catalogShot: {
        alt: 'Procedura guidata di Sandbox-It che riconosce un’app dal catalogo.',
        caption: 'Il riconoscimento automatico elimina i dubbi e consiglia subito un preset sicuro.',
        windowTitle: 'Aggiungi app — Catalogo',
      },
      inferenceShot: {
        alt: 'Selezione server di inferenza con Ollama raggiungibile e avviso per LM Studio.',
        caption: 'Autorizza solo i server IA locali con cui questo agente può comunicare.',
        windowTitle: 'Aggiungi app — Server IA locali',
      },
    },
    step2: {
      label: 'Passo 2 di 5',
      title: 'Scegli un livello con un clic',
      body: 'Ogni categoria offre preset pronti: Rigoroso, Bilanciato o Aperto. Se cambi qualcosa in seguito, Sandbox-It evidenzia cosa hai modificato — e puoi salvarlo come preset personale.',
      bullets: [
        '9 categorie e 23 preset inclusi per browser, agenti IA, chat, media e strumenti CLI.',
        'Salva ogni configurazione personalizzata come preset riutilizzabile.',
        'La scheda Panoramica mostra sempre in modo semplice cosa è consentito.',
      ],
      shot: {
        alt: 'Scheda Panoramica di Google Chrome con preset e badge Personalizzato.',
        caption: 'Panoramica Google Chrome: scegli un preset oppure modifica e salva il tuo.',
        windowTitle: 'Panoramica — Livelli di protezione',
      },
    },
    step3: {
      label: 'Passo 3 di 5',
      title: 'Esplora tutte le 7 schede',
      body: 'Clicca su una scheda per scoprire cosa controlla. Ognuna gestisce un singolo aspetto della sandbox, senza un muro di impostazioni.',
      appHeaderName: 'Claude Code',
      appHeaderSub: 'ai-agent · Preset Local Coding',
      protectedBadge: 'Protetto',
      tablistAria: 'Schede di configurazione di Sandbox-It',
      expertNoteTitle: 'Semplice di default — Modalità esperto quando serve',
      expertNoteBody:
        'Ogni app include un interruttore Esperto disattivato di default. Attivalo solo per opzioni avanzate come nodi dispositivo, porte locali, socket Unix o Mach lookup su macOS.',
      tabs: [
        {
          id: 'overview',
          label: 'Panoramica',
          screenshot: 'tab-overview',
          summary: 'Un riepilogo chiaro di cosa può toccare l’app, con preset in un clic.',
          points: [
            'Vedi cartelle, siti e hardware consentiti in un colpo d’occhio.',
            'Passa tra preset inclusi e personali con un solo clic.',
            'Nota subito se un preset è stato modificato o richiede attenzione.',
          ],
          screenshotMeta: {
            alt: 'Scheda Panoramica con riepilogo e preset di protezione.',
            caption: 'Panoramica riunisce sicurezza e preset in un unico posto ordinato.',
            windowTitle: 'Scheda 1 — Panoramica',
          },
        },
        {
          id: 'files',
          label: 'File e cartelle',
          screenshot: 'tab-files',
          summary: 'Decidi in quali cartelle l’app può leggere o salvare file.',
          points: [
            'Concedi solo le cartelle utili, come un progetto o Download.',
            'Tieni le cartelle sensibili off-limits per evitare modifiche accidentali.',
            'La cartella di configurazione propria dell’app resta protetta automaticamente.',
          ],
          screenshotMeta: {
            alt: 'Scheda File e cartelle con percorsi consentiti e bloccati.',
            caption: 'Limita l’accesso a cartelle specifiche invece dell’intera home.',
            windowTitle: 'Scheda 2 — File e cartelle',
          },
        },
        {
          id: 'network',
          label: 'Rete',
          screenshot: 'tab-network',
          summary: 'Scegli esattamente quali siti, indirizzi e porte l’app può contattare.',
          points: [
            'Consenti domini, wildcard, regole IPv4/IPv6 o host:porta precisi.',
            'Internet aperto è sempre una scelta esplicita — mai un wildcard nascosto.',
            'Per gli agenti IA trovi qui i server di inferenza locali.',
          ],
          screenshotMeta: {
            alt: 'Scheda Rete con domini consentiti e server IA locali.',
            caption: 'Consenti solo i siti e i server necessari all’app.',
            windowTitle: 'Scheda 3 — Rete',
          },
        },
        {
          id: 'hardware',
          label: 'Hardware e dispositivi',
          screenshot: 'tab-hardware',
          summary: 'Attiva o disattiva schermo, GPU, microfono, fotocamera, appunti e terminale.',
          points: [
            'Tieni webcam e microfono bloccati finché non servono per una chiamata.',
            'Le funzioni indispensabili restano bloccate su ON per evitare crash.',
            'Su macOS compaiono qui opzioni Seatbelt come Apple Events e segnali di processo.',
          ],
          screenshotMeta: {
            alt: 'Scheda Hardware con schermo protetto e interruttori audio, fotocamera e appunti.',
            caption: 'Interruttori chiari per schermo, audio, fotocamera, GPU e appunti.',
            windowTitle: 'Scheda 4 — Hardware e dispositivi',
          },
        },
        {
          id: 'credentials',
          label: 'Credenziali',
          screenshot: 'tab-credentials',
          summary: 'Tieni chiavi private, file di accesso e token ordinatamente fuori vista.',
          points: [
            'Blocca o maschera ~/.ssh, ~/.aws e file di token per singola app.',
            'Tieni le variabili d’ambiente segrete lontane da app non autorizzate.',
            'Su macOS il mascheramento file passa automaticamente al blocco sicuro.',
          ],
          screenshotMeta: {
            alt: 'Scheda Credenziali che nasconde chiavi SSH, AWS e variabili segrete.',
            caption: 'Tieni password, chiavi SSH e token API invisibili alle app che non servono.',
            windowTitle: 'Scheda 5 — Credenziali',
          },
        },
        {
          id: 'activity',
          label: 'Attività',
          screenshot: 'tab-activity',
          summary: 'Controlla dal vivo ogni tentativo bloccato o consentito con un clic.',
          points: [
            'Gli eventi ripetuti sono raggruppati con un contatore espandibile.',
            'Consenti o blocca siti web subito, senza riavviare l’app.',
            'Filtra rapidamente per parola chiave, tipo o backend in errore.',
          ],
          screenshotMeta: {
            alt: 'Scheda Attività con eventi raggruppati e pulsanti Consenti e Blocca.',
            caption: 'Log leggibili con pulsanti immediati Consenti e Blocca, e concessioni in lettura/scrittura per i percorsi bloccati.',
            windowTitle: 'Scheda 6 — Attività',
          },
        },
        {
          id: 'launch',
          label: 'Avvio',
          screenshot: 'tab-launch',
          summary: 'Decidi come avviare l’app — da Sandbox-It o dal menu di sistema.',
          points: [
            'Imposta la cartella di lavoro e gli argomenti opzionali.',
            'Dichiara i servizi backend da avviare nella stessa sandbox.',
            'Installa o rimuovi un launcher nativo nel menu con un clic.',
          ],
          screenshotMeta: {
            alt: 'Scheda Avvio con cartella di lavoro, backend Ollama e launcher installato.',
            caption: 'Avvia da Sandbox-It o aggiungi un’icona protetta al menu delle app.',
            windowTitle: 'Scheda 7 — Avvio',
          },
        },
      ],
    },
    step4: {
      label: 'Passo 4 di 5',
      title: 'Guarda cosa prova a fare un’app — e decidi',
      body: 'Nessun errore misterioso. Quando un’app chiede un sito o un file che non è ancora in elenco, appare raggruppato nella scheda Attività.',
      bullets: [
        'Consenti o Blocca aggiorna le regole web in tempo reale.',
        'Le regole dei file si fissano all’avvio: consentire una cartella offre un pulsante Riavvia.',
        'Usalo per scoprire cosa chiede davvero l’app e chiudere tutto il resto.',
      ],
      safetyTitle: 'Prevenzione crash integrata',
      safetyBody:
        'Sandbox-It evita blocchi accidentali: protegge le capacità essenziali e, se una regola blocca la cartella propria dell’app, la consente in sicurezza avvisandoti.',
      shot: {
        alt: 'Scheda Attività con tentativi bloccati e azioni con un clic.',
        caption: 'Decidi tu cosa passa — un pulsante alla volta.',
        windowTitle: 'Attività — Revisione dal vivo',
      },
    },
    step5: {
      label: 'Passo 5 di 5',
      title: 'Avvia da Sandbox-It — o dal menu normale',
      body: 'Una volta configurata, non serve nemmeno aprire Sandbox-It ogni volta. Installa un launcher nativo e avvia l’app protetta dal menu di Linux o macOS.',
      bullets: [
        'Crea file .desktop standard su Linux/WSL2 e pacchetti .app in ~/Applications su macOS.',
        'Protezione singola istanza: se l’app gira già senza protezione, Sandbox-It chiede di fermarla prima.',
        'I backend dichiarati girano nella stessa sandbox e la barra di sistema tiene tutto a portata di clic.',
      ],
      shot: {
        alt: 'Scheda Avvio con servizio backend e launcher nativo installato.',
        caption: 'Stessa icona, stesso menu — semplicemente protetta ogni volta che la apri.',
        windowTitle: 'Avvio — Launcher nativi e backend',
      },
    },
    nextTitle: 'Pronto a vedere come protegge davvero?',
    nextBody:
      'Scopri da cosa ti difende Sandbox-It, quali sono i limiti onesti e quali piattaforme sono supportate.',
    nextCta: 'Scopri sicurezza e funzioni',
    skipToDownload: 'Oppure vai subito a Scarica',
  },
  features: {
    eyebrow: 'Sicurezza e funzioni',
    title: 'Protezione chiara. Limiti onesti.',
    subtitle:
      'Sandbox-It usa le regole di sandbox integrate del tuo sistema — niente avvisi fastidiosi — ed è chiaro su cosa può e non può fare.',
    protectsTitle: 'Tranquillità ogni giorno',
    protectsSubtitle:
      'Quattro pensieri comuni che spariscono quando ogni app vede solo ciò che le serve.',
    pillars: [
      {
        title: 'Le chiavi private restano private',
        body: 'Tieni chiavi SSH, accessi cloud e token ordinatamente nascosti o mascherati per ogni app.',
        example: 'Esempio: un assistente di codice modifica il progetto senza vedere ~/.ssh o ~/.aws.',
      },
      {
        title: 'Nessuna telefonata a casa a sorpresa',
        body: 'La rete in uscita usa liste chiare per dominio e porta. Internet aperto è sempre una tua scelta.',
        example: 'Esempio: blocca server di telemetria sconosciuti lasciando attivo il sito che ti serve.',
      },
      {
        title: 'Nessuna modifica fuori posto',
        body: 'Se un agente IA troppo entusiasta o un pacchetto prova a toccare altri file, il sistema dice gentilmente di no.',
        example: 'Esempio: consenti di scrivere solo in una cartella di progetto proteggendo il resto.',
      },
      {
        title: 'Fotocamera e microfono solo su invito',
        body: 'Fotocamera, microfono, schermo, GPU, appunti e terminale sono semplici interruttori.',
        example: 'Esempio: naviga sul web tenendo microfono e webcam spenti.',
      },
    ],
    honestyTitle: 'Sviluppo iniziale — trasparente per scelta',
    honestyBody:
      'Sandbox-It è software sperimentale pre-1.0. Usa @bramvanoploo/sandbox-runtime (bubblewrap + seccomp su Linux/WSL2, Seatbelt su macOS) e oggi è best-effort.',
    honestyLimits: [
      'Non protegge da un kernel del sistema operativo compromesso.',
      'Non sostituisce un gestore di password o segreti.',
      'Non esegue in sandbox la finestra stessa di Sandbox-It.',
      'Le regole valgono per app, non per singolo processo figlio.',
    ],
    builtInTitle: 'Tutto il resto incluso',
    builtInSubtitle: 'Automazioni intelligenti che evitano la manutenzione manuale.',
    highlights: [
      {
        title: 'Catalogo di ~21.500 app',
        body: 'Riconoscimento immediato delle app Linux e macOS più diffuse con preset iniziale adatto.',
      },
      {
        title: 'Protezione server IA locali',
        body: 'Verifica Ollama, LM Studio, llama.cpp, vLLM e altri — autorizza solo gli indirizzi scelti.',
      },
      {
        title: 'Prevenzione crash e cartelle proprie',
        body: 'Le funzioni necessarie restano protette, i dati propri scrivibili e gli errori segnalati.',
      },
      {
        title: 'Launcher nativi e backend',
        body: 'Avvia protetto dal menu normale con servizi di supporto nella stessa sandbox.',
      },
      {
        title: 'Tray di sistema e avvio automatico',
        body: 'Tieni sott’occhio le sessioni attive (con icone opzionali per app) evitando chiusure accidentali.',
      },
      {
        title: 'Diagnostica e aggiornamenti firmati',
        body: 'Controlli integrati chiari e aggiornamenti automatici firmati per AppImage e macOS .app.',
      },
    ],
    diagnosticsShot: {
      alt: 'Schermata Sistema e diagnostica con stato di Linux, bubblewrap, socat, schermo e audio.',
      caption: 'Sistema e diagnostica controlla il computer e spiega in modo semplice se manca qualcosa.',
      windowTitle: 'Sistema e diagnostica — Controllo',
    },
    platformsTitle: 'Piattaforme supportate',
    platformsSubtitle: 'Un’interfaccia chiara su Linux, WSL2 e macOS.',
    tableHeaders: {
      platform: 'Piattaforma',
      engine: 'Motore sandbox',
      launchers: 'Launcher nativi',
      notes: 'Note',
    },
    platforms: [
      {
        name: 'Linux (X11 / Wayland, tutti i WM e DE)',
        engine: 'bubblewrap + seccomp',
        launchers: '.desktop in ~/.local/share/applications',
        notes: 'Richiede bwrap e socat; avvio automatico XDG supportato.',
      },
      {
        name: 'WSL2 / WSLg',
        engine: 'bubblewrap + seccomp',
        launchers: 'Voci .desktop',
        notes: 'Supporta /mnt/wslg e /dev/dxg; serve l’IP di Windows per i server IA senza rete speculare.',
      },
      {
        name: 'macOS (Apple Silicon e Intel)',
        engine: 'Seatbelt (sandbox-exec)',
        launchers: 'Wrapper .app in ~/Applications',
        notes: 'Binario universale; LaunchAgent; si applicano TCC e Gatekeeper.',
      },
    ],
    noWindowsNote: 'Windows nativo non è ancora supportato (usa WSL2 / WSLg su Windows).',
    nextTitle: 'Pronto a provare Sandbox-It?',
    nextBody: 'Scarica l’ultima versione per il tuo sistema e isola la prima app in circa un minuto.',
    nextCta: 'Vai a Scarica',
  },
  download: {
    eyebrow: 'Scarica',
    title: 'Ottieni Sandbox-It v{version}',
    subtitle:
      'Gratuito, open source (GPL-2.0) e scaricato direttamente da GitHub Releases. Scegli il tuo sistema.',
    releaseBadge: 'Ultima versione: v{version}',
    licenseBadge: 'GPL-2.0 Open Source',
    releaseNotesLink: 'Leggi le note di rilascio',
    tablistAria: 'Scegli il sistema operativo',
    tabs: {
      linux: 'Linux',
      macos: 'macOS',
      wsl2: 'WSL2 / WSLg',
    },
    recommendedBadge: 'Consigliato',
    autoUpdatesNote: 'Supporta aggiornamenti automatici firmati',
    linux: {
      appImageTitle: 'AppImage (x86_64)',
      appImageBody:
        'Funziona su quasi ogni distribuzione Linux senza installazione. Scelta migliore per gli aggiornamenti automatici.',
      appImageButton: 'Scarica AppImage',
      appImageMeta: 'Solo x86_64 · Aggiornamenti firmati',
      debTitle: 'Debian / Ubuntu (.deb)',
      debBody: 'Pacchetto nativo per Ubuntu, Debian, Linux Mint, Pop!_OS e derivate.',
      rpmTitle: 'Fedora / RHEL (.rpm)',
      rpmBody: 'Pacchetto nativo per Fedora, openSUSE e distribuzioni basate su RPM.',
      x64Label: 'Scarica x86_64',
      arm64Label: 'Scarica ARM64',
      depsTitle: 'Dipendenze Linux',
      depsBody:
        'Assicurati che bubblewrap (bwrap) e socat siano installati. Se manca qualcosa, Sistema e diagnostica te lo segnala subito.',
    },
    macos: {
      dmgTitle: 'Installer universale (.dmg)',
      dmgBody:
        'Un solo download per Apple Silicon (serie M) e Intel. Trascina Sandbox-It in Applicazioni e aprilo.',
      dmgButton: 'Scarica .dmg universale',
      dmgMeta: 'Apple Silicon e Intel · Aggiornamenti firmati',
      noteTitle: 'Nota macOS',
      noteBody:
        'Usa Seatbelt (sandbox-exec) integrato e crea launcher .app in ~/Applications. Si applicano TCC e Gatekeeper.',
    },
    wsl2: {
      title: 'Uso su WSL2 / WSLg',
      body: 'Installa il pacchetto Linux .deb o l’AppImage x86_64 nella tua distribuzione WSL2. Funziona con /mnt/wslg e /dev/dxg.',
      debX64Button: '.deb (x86_64)',
      debArm64Button: '.deb (ARM64)',
      appImageButton: 'AppImage (x86_64)',
      noteTitle: 'Collegarsi ai server IA su Windows',
      noteBody:
        'Se Ollama o LM Studio gira su Windows anziché dentro WSL2, consenti l’IP host di Windows salvo rete speculare.',
    },
    allAssetsLink: 'Sfoglia tutti i file e le firme su GitHub',
    firstMinuteTitle: 'I tuoi primi 60 secondi',
    firstMinuteSteps: [
      {
        number: '1',
        title: 'Installa e apri Sandbox-It',
        body: 'Avvia Sandbox-It e controlla Sistema e diagnostica per verificare che sia tutto pronto.',
      },
      {
        number: '2',
        title: 'Clicca Aggiungi e scegli un’app',
        body: 'Il catalogo riconosce le app diffuse e propone un preset equilibrato con un clic.',
      },
      {
        number: '3',
        title: 'Avvia — o crea una scorciatoia',
        body: 'Premi Avvia per osservare dal vivo o installa un launcher nel tuo menu normale.',
      },
    ],
    linksTitle: 'Link utili',
    links: {
      github: 'Codice sorgente su GitHub',
      usage: 'Guida all’uso',
      architecture: 'Come funziona internamente',
      runtime: 'Motore sandbox-runtime',
    },
  },
};
