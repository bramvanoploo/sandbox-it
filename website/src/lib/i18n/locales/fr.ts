import type { Messages } from '../types';

export const fr: Messages = {
  meta: {
    description:
      'Sandbox-It vous donne un contrôle simple en un clic sur ce que vos applications et agents IA peuvent utiliser sous Linux, WSL2 et macOS.',
    titles: {
      home: 'Sandbox-It — Sandboxing simple pour apps & agents IA',
      walkthrough: 'Visite guidée — Sandbox-It',
      features: 'Sécurité & fonctionnalités — Sandbox-It',
      download: 'Télécharger — Sandbox-It',
    },
  },
  common: {
    skipToContent: 'Aller au contenu principal',
    brandLabel: 'Accueil Sandbox-It',
    zoomHint: 'Cliquer pour agrandir',
    closeLightbox: 'Fermer la capture agrandie',
    openMenu: 'Ouvrir le menu',
    closeMenu: 'Fermer le menu',
    switchToLight: 'Passer au thème clair',
    switchToDark: 'Passer au thème sombre',
    languageLabel: 'Langue',
    nextStepLabel: 'Étape suivante',
    backToTop: 'Haut de page',
    badgeVersion: 'v{version}',
  },
  splash: {
    ariaLabel: 'Chargement de Sandbox-It',
    caption: 'Chargement de Sandbox-It…',
    skipHint: 'Cliquez n’importe où pour passer',
  },
  earlyDev: {
    badge: 'Développement précoce et actif',
    splashLabel: 'Développement précoce et actif — attendez-vous à des bugs et des fonctions manquantes',
    bannerText:
      'Sandbox-It est en développement précoce et actif. Il contient certainement des bugs, des imperfections et des fonctionnalités manquantes — utilisez-le avec prudence.',
  },
  nav: {
    primaryAria: 'Navigation principale',
    home: 'Accueil',
    walkthrough: 'Visite guidée',
    features: 'Fonctions',
    download: 'Télécharger',
    downloadCta: 'Télécharger',
  },
  footer: {
    tagline:
      'Un sandboxing simple en un clic pour Linux, WSL2 et macOS. Conçu pour garder vos fichiers, vos comptes et votre vie privée entre vos mains.',
    replayIntro: 'Revoir l’intro',
    github: 'GitHub',
    docs: 'Documentation',
    engine: 'sandbox-runtime',
    license: 'Licence GPL-2.0',
  },
  home: {
    badge: 'v{version} · Linux, WSL2 & macOS',
    title: 'Décidez de ce que vos apps — et agents IA — peuvent atteindre.',
    subtitle:
      'Les apps peuvent être un peu curieuses, et les assistants IA adorent se promener. Sandbox-It offre à chacun un espace bien rangé avec uniquement les dossiers, sites et appareils que vous autorisez.',
    primaryCta: 'Suivre la visite guidée',
    secondaryCta: 'Télécharger v{version}',
    heroScreenshot: {
      alt: 'Fenêtre principale de Sandbox-It montrant Claude Code protégé dans un bac à sable avec un badge en direct.',
      caption: 'Claude Code tourne en sécurité dans Sandbox-It — sans commande à mémoriser.',
      windowTitle: 'Sandbox-It — Session protégée',
    },
    problemEyebrow: 'Pourquoi isoler ?',
    problemTitle: 'Vos apps n’ont pas besoin des clés de toute la maison.',
    problemSubtitle:
      'Une messagerie ou un assistant de code n’a besoin que de quelques dossiers et sites — pas de tout votre ordinateur.',
    problems: [
      {
        number: '01',
        title: 'Les apps du quotidien sont un peu trop curieuses',
        body: 'Par défaut, la plupart des logiciels peuvent jeter un œil à vos documents, profils de navigateur et identifiants — même sans bonne raison.',
      },
      {
        number: '02',
        title: 'Les assistants IA sont zélés — parfois un peu trop',
        body: 'Les agents de code lisent des fichiers, lancent des commandes et improvisent. Un espace clair garde vos clés SSH, jetons cloud et dossiers personnels hors de portée.',
      },
      {
        number: '03',
        title: 'Le sandboxing système demande d’habitude un manuel',
        body: 'Votre système dispose déjà d’excellents murs intégrés (bubblewrap, seccomp, Seatbelt), mais les configurer à la main ne fait rêver personne un dimanche après-midi.',
      },
    ],
    promiseEyebrow: 'Comment Sandbox-It aide',
    promiseTitle: 'Une protection solide en trois étapes simples.',
    promiseSubtitle:
      'Sandbox-It gère les réglages délicats en coulisses pour que chacun puisse isoler une app en moins d’une minute.',
    steps: [
      {
        number: '1',
        title: 'Choisissez une app',
        body: 'Sélectionnez une application installée ou tapez une commande. Sandbox-It reconnaît environ 21 500 apps automatiquement.',
      },
      {
        number: '2',
        title: 'Choisissez un niveau',
        body: 'Sélectionnez Strict, Équilibré ou Ouvert en un clic. Chaque préréglage laisse l’app fonctionner tout en cachant le superflu.',
      },
      {
        number: '3',
        title: 'Gardez la main',
        body: 'Lancez normalement et voyez les accès bloqués en direct. Autorisez ou bloquez en un clic — sans terminal.',
      },
    ],
    nextTitle: 'Envie de voir chaque écran de près ?',
    nextBody:
      'Suivez la visite en 5 étapes pour découvrir comment ajouter une app, choisir un préréglage et surveiller l’activité en direct.',
    nextCta: 'Démarrer la visite',
  },
  walkthrough: {
    eyebrow: 'Visite guidée',
    title: 'Protégez n’importe quelle app, étape par étape.',
    subtitle:
      'Une idée à la fois. Sans jargon. Toutes les images ci-dessous sont de vraies captures de Sandbox-It.',
    progressAria: 'Étapes de la visite',
    progressItems: [
      { href: '#step-add', label: '1. Ajouter' },
      { href: '#step-preset', label: '2. Préréglage' },
      { href: '#step-tabs', label: '3. 7 onglets' },
      { href: '#step-activity', label: '4. Activité' },
      { href: '#step-launch', label: '5. Lancer' },
    ],
    step1: {
      label: 'Étape 1 sur 5',
      title: 'Ajoutez une app en quelques secondes',
      body: 'Cliquez sur Ajouter, choisissez une app ou une commande, et Sandbox-It remplit les réglages adaptés. Son catalogue connaît environ 21 500 apps Linux et macOS — et devine la bonne catégorie pour vos scripts.',
      switcherAria: 'Choisir un exemple d’assistant',
      catalogTab: 'Toute app (Catalogue)',
      inferenceTab: 'Agents IA & modèles locaux',
      catalogNote:
        'Les apps reconnues passent directement au choix du niveau de protection — sans règle manuelle.',
      inferenceNote:
        'Pour les agents IA, Sandbox-It détecte vos serveurs locaux (Ollama, LM Studio, llama.cpp, vLLM, etc.) et autorise uniquement ceux que vous cochez.',
      catalogShot: {
        alt: 'Assistant Sandbox-It reconnaissant une application dans le catalogue et proposant des préréglages.',
        caption: 'La reconnaissance automatique élimine les hésitations et suggère un départ sûr.',
        windowTitle: 'Ajouter une app — Catalogue',
      },
      inferenceShot: {
        alt: 'Étape des serveurs d’inférence montrant Ollama joignable et une indication pour LM Studio.',
        caption: 'N’autorisez que les serveurs IA locaux avec lesquels cet agent peut communiquer.',
        windowTitle: 'Ajouter une app — Serveurs IA locaux',
      },
    },
    step2: {
      label: 'Étape 2 sur 5',
      title: 'Choisissez un niveau en un clic',
      body: 'Chaque catégorie propose des préréglages prêts à l’emploi : Strict, Équilibré ou Ouvert. Modifiez un détail plus tard et Sandbox-It indique clairement ce qui a changé — vous pouvez aussi en faire votre propre préréglage.',
      bullets: [
        '9 catégories et 23 préréglages intégrés pour navigateurs, agents IA, messageries, médias et outils CLI.',
        'Enregistrez vos réglages favoris comme préréglage réutilisable pour une catégorie ou toutes les apps.',
        'L’onglet Aperçu résume toujours simplement ce qui est autorisé.',
      ],
      shot: {
        alt: 'Onglet Aperçu de Google Chrome avec les préréglages de protection et la mention Personnalisé.',
        caption: 'Aperçu de Google Chrome : choisissez un préréglage ou personnalisez et enregistrez le vôtre.',
        windowTitle: 'Aperçu — Niveaux de protection',
      },
    },
    step3: {
      label: 'Étape 3 sur 5',
      title: 'Explorez les 7 onglets de réglage',
      body: 'Cliquez sur un onglet pour voir son contenu. Chaque onglet gère un seul aspect précis du bac à sable, pour éviter un mur d’options.',
      appHeaderName: 'Claude Code',
      appHeaderSub: 'ai-agent · Préréglage Local Coding',
      protectedBadge: 'Protégé',
      tablistAria: 'Onglets de configuration Sandbox-It',
      expertNoteTitle: 'Simple par défaut — Mode expert quand vous le souhaitez',
      expertNoteBody:
        'Chaque app dispose d’un mode Expert désactivé par défaut. Activez-le uniquement pour les options avancées : périphériques, ports locaux, sockets Unix ou Mach lookup sur macOS.',
      tabs: [
        {
          id: 'overview',
          label: 'Aperçu',
          screenshot: 'tab-overview',
          summary: 'Un résumé calme de ce que l’app peut toucher et les préréglages en un clic.',
          points: [
            'Visualisez dossiers, sites et matériel autorisés d’un seul coup d’œil.',
            'Passez d’un préréglage intégré à un préréglage personnel en un clic.',
            'Repérez immédiatement toute modification ou alerte.',
          ],
          screenshotMeta: {
            alt: 'Onglet Aperçu de Sandbox-It avec cartes de résumé et préréglages.',
            caption: 'Aperçu rassemble le bilan de sécurité et les préréglages au même endroit.',
            windowTitle: 'Onglet 1 — Aperçu',
          },
        },
        {
          id: 'files',
          label: 'Fichiers & dossiers',
          screenshot: 'tab-files',
          summary: 'Choisissez quels dossiers l’app peut lire ou modifier.',
          points: [
            'N’accordez que les dossiers utiles, comme un projet précis ou Téléchargements.',
            'Gardez les zones sensibles hors d’atteinte pour éviter toute modification accidentelle.',
            'Le dossier de configuration propre à l’app reste protégé automatiquement.',
          ],
          screenshotMeta: {
            alt: 'Onglet Fichiers et dossiers montrant les dossiers autorisés et bloqués.',
            caption: 'Limitez l’accès aux fichiers à quelques dossiers au lieu de tout votre dossier personnel.',
            windowTitle: 'Onglet 2 — Fichiers & dossiers',
          },
        },
        {
          id: 'network',
          label: 'Réseau',
          screenshot: 'tab-network',
          summary: 'Décidez précisément quels sites, adresses et ports l’app peut joindre.',
          points: [
            'Autorisez domaines, jokers, règles IPv4/IPv6 ou entrées host:port exactes.',
            'L’internet ouvert est toujours un choix explicite — jamais un joker caché.',
            'Les agents IA affichent ici directement la carte des serveurs locaux.',
          ],
          screenshotMeta: {
            alt: 'Onglet Réseau avec domaines autorisés et serveurs IA locaux.',
            caption: 'Autorisez uniquement les sites et serveurs nécessaires à l’app.',
            windowTitle: 'Onglet 3 — Réseau',
          },
        },
        {
          id: 'hardware',
          label: 'Matériel & appareils',
          screenshot: 'tab-hardware',
          summary: 'Activez ou coupez l’écran, le GPU, le micro, la caméra, le presse-papiers et le terminal.',
          points: [
            'Gardez caméra et micro coupés jusqu’à ce que vous passiez un appel.',
            'Les fonctions indispensables au lancement sont verrouillées pour éviter les plantages.',
            'Sur macOS, les options Seatbelt comme Apple Events s’affichent ici.',
          ],
          screenshotMeta: {
            alt: 'Onglet Matériel avec option écran verrouillée et interrupteurs audio, caméra et presse-papiers.',
            caption: 'Des interrupteurs clairs pour l’écran, le son, la caméra, le GPU et le presse-papiers.',
            windowTitle: 'Onglet 4 — Matériel & appareils',
          },
        },
        {
          id: 'credentials',
          label: 'Identifiants',
          screenshot: 'tab-credentials',
          summary: 'Gardez vos clés secrètes, fichiers de connexion et jetons bien à l’abri des regards.',
          points: [
            'Bloquez ou masquez ~/.ssh, ~/.aws et vos fichiers de jetons par application.',
            'Écartez les variables d’environnement sensibles des apps qui n’en ont pas besoin.',
            'Sur macOS, le masquage bascule automatiquement vers un blocage sûr.',
          ],
          screenshotMeta: {
            alt: 'Onglet Identifiants cachant les clés SSH, AWS et les variables secrètes.',
            caption: 'Gardez mots de passe, clés SSH et jetons API invisibles quand ils sont inutiles.',
            windowTitle: 'Onglet 5 — Identifiants',
          },
        },
        {
          id: 'activity',
          label: 'Activité',
          screenshot: 'tab-activity',
          summary: 'Suivez chaque tentative bloquée ou autorisée en direct et agissez en un clic.',
          points: [
            'Les événements répétés sont regroupés sur une ligne avec compteur dépliable.',
            'Autorisez ou bloquez un site instantanément sans redémarrer l’app.',
            'Filtrez par mot-clé, catégorie ou service backend en erreur.',
          ],
          screenshotMeta: {
            alt: 'Onglet Activité avec tentatives bloquées regroupées et boutons Autoriser/Refuser.',
            caption: 'Un journal lisible avec des boutons simples Autoriser et Refuser, et des accès lecture/écriture pour les chemins bloqués.',
            windowTitle: 'Onglet 6 — Activité',
          },
        },
        {
          id: 'launch',
          label: 'Lancement',
          screenshot: 'tab-launch',
          summary: 'Choisissez comment l’app démarre — depuis Sandbox-It ou votre menu habituel.',
          points: [
            'Définissez le dossier de travail et les arguments optionnels.',
            'Déclarez des services backend qui tourneront dans le même bac à sable.',
            'Installez ou retirez un lanceur natif dans votre menu en un clic.',
          ],
          screenshotMeta: {
            alt: 'Onglet Lancement avec dossier de travail, backend Ollama et lanceur installé.',
            caption: 'Lancez depuis Sandbox-It ou ajoutez un raccourci protégé à votre menu d’apps.',
            windowTitle: 'Onglet 7 — Lancement',
          },
        },
      ],
    },
    step4: {
      label: 'Étape 4 sur 5',
      title: 'Voyez ce qu’une app essaie — et répondez oui ou non',
      body: 'Plus d’erreurs mystérieuses. Quand une app demande un site ou un fichier absent de sa liste, cela apparaît proprement regroupé dans l’onglet Activité.',
      bullets: [
        'Autoriser ou Bloquer un site met à jour la session en cours immédiatement.',
        'Les règles de fichiers sont fixées au démarrage : autoriser un dossier propose un bouton Redémarrer.',
        'Servez-vous-en pour apprendre ce que l’app demande vraiment et verrouiller le reste.',
      ],
      safetyTitle: 'Prévention des plantages intégrée',
      safetyBody:
        'Sandbox-It évite les blocages involontaires : les capacités essentielles sont protégées, et si une règle bloque le propre dossier de l’app, il est autorisé en sécurité avec un message clair.',
      shot: {
        alt: 'Onglet Activité montrant les tentatives bloquées regroupées et les actions en un clic.',
        caption: 'Vous décidez ce qui passe — un bouton simple à la fois.',
        windowTitle: 'Activité — Contrôle en direct',
      },
    },
    step5: {
      label: 'Étape 5 sur 5',
      title: 'Lancez depuis Sandbox-It — ou votre menu habituel',
      body: 'Une fois configurée, plus besoin d’ouvrir Sandbox-It à chaque fois. Installez un lanceur natif et ouvrez l’app protégée depuis votre menu sur Linux ou macOS.',
      bullets: [
        'Crée un raccourci .desktop sous Linux/WSL2 et un bundle .app dans ~/Applications sous macOS.',
        'Garde d’instance unique : si l’app tourne déjà sans protection, Sandbox-It propose de l’arrêter avant de relancer.',
        'Les backends déclarés démarrent dans le même bac à sable et la barre système garde tout à portée de clic.',
      ],
      shot: {
        alt: 'Onglet Lancement montrant un service backend et un lanceur natif installé.',
        caption: 'Même icône, même menu — simplement protégée à chaque ouverture.',
        windowTitle: 'Lancement — Lanceurs natifs & backends',
      },
    },
    nextTitle: 'Prêt à voir comment la sécurité est assurée ?',
    nextBody:
      'Découvrez ce que Sandbox-It protège, ses limites honnêtes et les plateformes prises en charge.',
    nextCta: 'Voir sécurité & fonctions',
    skipToDownload: 'Ou aller directement au téléchargement',
  },
  features: {
    eyebrow: 'Sécurité & fonctionnalités',
    title: 'Protection claire. Limites honnêtes.',
    subtitle:
      'Sandbox-It utilise les règles de bac à sable intégrées à votre système — sans pop-ups agaçants — et reste franc sur ce qu’il fait et ne fait pas.',
    protectsTitle: 'La tranquillité au quotidien',
    protectsSubtitle:
      'Quatre soucis courants qui disparaissent quand chaque app ne voit que le nécessaire.',
    pillars: [
      {
        title: 'Vos clés privées restent privées',
        body: 'Gardez vos clés SSH, accès cloud et fichiers de jetons sagement cachés ou masqués par application.',
        example: 'Exemple : un assistant de code modifie votre projet sans jamais voir ~/.ssh ni ~/.aws.',
      },
      {
        title: 'Pas d’appels surprise vers l’extérieur',
        body: 'Le réseau sortant fonctionne par listes claires de domaines et ports. L’internet ouvert reste toujours votre choix.',
        example: 'Exemple : bloquez des serveurs de télémétrie tout en gardant le site utile.',
      },
      {
        title: 'Aucune écriture égarée',
        body: 'Si un agent IA un peu trop zélé ou un paquet douteux vise d’autres fichiers, le système dit poliment non.',
        example: 'Exemple : autorisez l’écriture dans un seul dossier projet et protégez le reste.',
      },
      {
        title: 'Caméra & micro sur invitation',
        body: 'Caméra, micro, écran, GPU, presse-papiers et terminal sont de simples interrupteurs oui/non.',
        example: 'Exemple : laissez votre navigateur accéder au web avec micro et caméra coupés.',
      },
    ],
    honestyTitle: 'Développement précoce — transparence totale',
    honestyBody:
      'Sandbox-It est un logiciel expérimental pré-1.0. La protection passe par @bramvanoploo/sandbox-runtime (bubblewrap + seccomp sous Linux/WSL2, Seatbelt sous macOS) et reste aujourd’hui au mieux de ses capacités.',
    honestyLimits: [
      'Ne protège pas contre un noyau de système d’exploitation compromis.',
      'Ne remplace pas un gestionnaire de mots de passe ou de secrets.',
      'Ne place pas la fenêtre graphique de Sandbox-It elle-même en bac à sable.',
      'Les règles s’appliquent par application, pas par sous-processus individuel.',
    ],
    builtInTitle: 'Tout ce qui est inclus',
    builtInSubtitle: 'Des automatisations pensées pour éviter l’entretien manuel.',
    highlights: [
      {
        title: 'Catalogue de ~21 500 apps',
        body: 'Reconnaissance instantanée des apps Linux et macOS populaires avec la bonne catégorie dès le départ.',
      },
      {
        title: 'Protection des serveurs IA locaux',
        body: 'Sonde Ollama, LM Studio, llama.cpp, vLLM et plus — n’autorise que les adresses choisies.',
      },
      {
        title: 'Anti-plantage & dossiers propres',
        body: 'Les capacités requises sont protégées, les dossiers propres restent accessibles et les erreurs sont signalées.',
      },
      {
        title: 'Lanceurs natifs & backends',
        body: 'Lancez depuis votre menu habituel avec les services associés dans le même bac à sable.',
      },
      {
        title: 'Barre système & démarrage auto',
        body: 'Gardez les sessions actives visibles (icônes par app en option) et évitez de fermer sous une app en cours.',
      },
      {
        title: 'Diagnostics & mises à jour signées',
        body: 'Des vérifications claires signalent ce qui manque, avec mises à jour signées sur AppImage et macOS .app.',
      },
    ],
    diagnosticsShot: {
      alt: 'Écran Système & Diagnostics affichant l’état de Linux, bubblewrap, socat, serveur graphique et audio.',
      caption: 'Système & Diagnostics vérifie votre ordinateur et explique simplement tout élément manquant.',
      windowTitle: 'Système & Diagnostics — Vérification',
    },
    platformsTitle: 'Plateformes prises en charge',
    platformsSubtitle: 'Une interface apaisée sur Linux, WSL2 et macOS.',
    tableHeaders: {
      platform: 'Plateforme',
      engine: 'Moteur sandbox',
      launchers: 'Lanceurs natifs',
      notes: 'Notes',
    },
    platforms: [
      {
        name: 'Linux (X11 / Wayland, tous WM & DE)',
        engine: 'bubblewrap + seccomp',
        launchers: '.desktop dans ~/.local/share/applications',
        notes: 'Requiert bwrap et socat ; démarrage auto XDG pris en charge.',
      },
      {
        name: 'WSL2 / WSLg',
        engine: 'bubblewrap + seccomp',
        launchers: 'Entrées .desktop',
        notes: 'Prend en charge /mnt/wslg et /dev/dxg ; IP hôte Windows requise pour les serveurs IA sans réseau miroir.',
      },
      {
        name: 'macOS (Apple Silicon & Intel)',
        engine: 'Seatbelt (sandbox-exec)',
        launchers: 'Wrapper .app dans ~/Applications',
        notes: 'Binaire universel ; démarrage via LaunchAgent ; TCC et Gatekeeper s’appliquent.',
      },
    ],
    noWindowsNote: 'Windows natif n’est pas encore pris en charge (utilisez WSL2 / WSLg).',
    nextTitle: 'Prêt à essayer Sandbox-It ?',
    nextBody: 'Téléchargez la dernière version et isolez votre première app en une minute environ.',
    nextCta: 'Aller au téléchargement',
  },
  download: {
    eyebrow: 'Téléchargement',
    title: 'Obtenir Sandbox-It v{version}',
    subtitle:
      'Gratuit, open source (GPL-2.0) et publié directement sur GitHub Releases. Choisissez votre système ci-dessous.',
    releaseBadge: 'Dernière version : v{version}',
    licenseBadge: 'GPL-2.0 Open Source',
    releaseNotesLink: 'Voir les notes de version',
    tablistAria: 'Choisissez votre système',
    tabs: {
      linux: 'Linux',
      macos: 'macOS',
      wsl2: 'WSL2 / WSLg',
    },
    recommendedBadge: 'Recommandé',
    autoUpdatesNote: 'Prend en charge les mises à jour automatiques signées',
    linux: {
      appImageTitle: 'AppImage (x86_64)',
      appImageBody:
        'Fonctionne sur presque toutes les distributions Linux sans installation. Le meilleur choix pour les mises à jour automatiques.',
      appImageButton: 'Télécharger AppImage',
      appImageMeta: 'x86_64 uniquement · Mises à jour signées',
      debTitle: 'Debian / Ubuntu (.deb)',
      debBody: 'Paquet natif pour Ubuntu, Debian, Linux Mint, Pop!_OS et dérivés.',
      rpmTitle: 'Fedora / RHEL (.rpm)',
      rpmBody: 'Paquet natif pour Fedora, openSUSE et distributions basées sur RPM.',
      x64Label: 'Télécharger x86_64',
      arm64Label: 'Télécharger ARM64',
      depsTitle: 'Dépendances Linux',
      depsBody:
        'Assurez-vous que bubblewrap (bwrap) et socat sont installés. En cas d’oubli, Système & Diagnostics vous l’indique aussitôt.',
    },
    macos: {
      dmgTitle: 'Installateur universel (.dmg)',
      dmgBody:
        'Un seul téléchargement pour Apple Silicon (série M) et Intel. Glissez Sandbox-It dans Applications et ouvrez-le.',
      dmgButton: 'Télécharger le .dmg universel',
      dmgMeta: 'Apple Silicon & Intel · Mises à jour signées',
      noteTitle: 'Note macOS',
      noteBody:
        'Utilise le moteur intégré Seatbelt (sandbox-exec) et crée des lanceurs .app dans ~/Applications. Les invites TCC et Gatekeeper s’appliquent.',
    },
    wsl2: {
      title: 'Utiliser sur WSL2 / WSLg',
      body: 'Installez le paquet Linux .deb ou l’AppImage x86_64 dans votre distribution WSL2. Sandbox-It fonctionne avec /mnt/wslg et /dev/dxg.',
      debX64Button: '.deb (x86_64)',
      debArm64Button: '.deb (ARM64)',
      appImageButton: 'AppImage (x86_64)',
      noteTitle: 'Se connecter aux serveurs IA sous Windows',
      noteBody:
        'Si Ollama ou LM Studio tourne côté Windows plutôt que dans WSL2, autorisez l’IP hôte Windows sauf si le réseau miroir est actif.',
    },
    allAssetsLink: 'Voir tous les fichiers et signatures sur GitHub',
    firstMinuteTitle: 'Vos 60 premières secondes',
    firstMinuteSteps: [
      {
        number: '1',
        title: 'Installez et ouvrez Sandbox-It',
        body: 'Lancez Sandbox-It et jetez un œil à Système & Diagnostics pour vérifier que tout est prêt.',
      },
      {
        number: '2',
        title: 'Cliquez sur Ajouter et choisissez une app',
        body: 'Le catalogue reconnaît les apps courantes et propose un préréglage équilibré en un clic.',
      },
      {
        number: '3',
        title: 'Lancez — ou ajoutez un raccourci menu',
        body: 'Cliquez sur Lancer pour observer l’activité, ou créez un lanceur pour votre menu habituel.',
      },
    ],
    linksTitle: 'Liens utiles',
    links: {
      github: 'Code source sur GitHub',
      usage: 'Guide d’utilisation',
      architecture: 'Fonctionnement interne',
      runtime: 'Moteur sandbox-runtime',
    },
  },
};
