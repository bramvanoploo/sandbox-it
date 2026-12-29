import type { Messages } from '../types';

export const es: Messages = {
  meta: {
    description:
      'Sandbox-It te da control sencillo con un solo clic sobre lo que pueden usar tus aplicaciones y agentes de IA en Linux, WSL2 y macOS.',
    titles: {
      home: 'Sandbox-It — Sandboxing sencillo para apps y agentes IA',
      walkthrough: 'Guía paso a paso — Sandbox-It',
      features: 'Seguridad y funciones — Sandbox-It',
      download: 'Descargar — Sandbox-It',
    },
  },
  common: {
    skipToContent: 'Ir al contenido principal',
    brandLabel: 'Inicio de Sandbox-It',
    zoomHint: 'Haz clic para ampliar',
    closeLightbox: 'Cerrar captura ampliada',
    openMenu: 'Abrir menú de navegación',
    closeMenu: 'Cerrar menú de navegación',
    switchToLight: 'Cambiar a tema claro',
    switchToDark: 'Cambiar a tema oscuro',
    languageLabel: 'Idioma',
    nextStepLabel: 'Siguiente paso',
    backToTop: 'Volver arriba',
    badgeVersion: 'v{version}',
  },
  splash: {
    ariaLabel: 'Cargando Sandbox-It',
    caption: 'Cargando Sandbox-It…',
    skipHint: 'Haz clic en cualquier lugar para omitir',
  },
  earlyDev: {
    badge: 'Desarrollo temprano y activo',
    splashLabel: 'Desarrollo temprano y activo — habrá errores y funciones pendientes',
    bannerText:
      'Sandbox-It está en una fase temprana y activa de desarrollo. Con seguridad contiene errores, detalles por pulir y funciones que aún faltan — úsalo con cuidado.',
  },
  nav: {
    primaryAria: 'Navegación principal',
    home: 'Inicio',
    walkthrough: 'Guía',
    features: 'Funciones',
    download: 'Descargar',
    downloadCta: 'Descargar',
  },
  footer: {
    tagline:
      'Aislamiento tranquilo en un clic para Linux, WSL2 y macOS. Hecho para mantener tus archivos, cuentas y privacidad bajo tu control.',
    replayIntro: 'Repetir intro',
    github: 'GitHub',
    docs: 'Documentación',
    engine: 'sandbox-runtime',
    license: 'Licencia GPL-2.0',
  },
  home: {
    badge: 'v{version} · Linux, WSL2 y macOS',
    title: 'Decide a qué pueden acceder tus apps —y tus agentes de IA—.',
    subtitle:
      'Las apps pueden ser un poco curiosas, y los asistentes de IA adoran pasearse. Sandbox-It le da a cada una un espacio ordenado con solo las carpetas, sitios y dispositivos que tú autorices.',
    primaryCta: 'Ver la guía paso a paso',
    secondaryCta: 'Descargar v{version}',
    heroScreenshot: {
      alt: 'Ventana principal de Sandbox-It con Claude Code ejecutándose en un entorno protegido.',
      caption: 'Claude Code protegido dentro de Sandbox-It — sin comandos que memorizar.',
      windowTitle: 'Sandbox-It — Sesión protegida',
    },
    problemEyebrow: '¿Por qué aislar?',
    problemTitle: 'Tus apps no necesitan las llaves de toda la casa.',
    problemSubtitle:
      'Un chat o un asistente de código solo necesita unas cuantas carpetas y sitios — no todo tu ordenador.',
    problems: [
      {
        number: '01',
        title: 'Las apps normales son un poco curiosas de más',
        body: 'Por defecto, la mayoría de programas pueden curiosear tus documentos, perfiles del navegador y credenciales guardadas — incluso sin motivo.',
      },
      {
        number: '02',
        title: 'Los asistentes de IA son entusiastas — a veces demasiado',
        body: 'Los agentes de código leen archivos, ejecutan comandos e improvisan. Darles un espacio claro mantiene tus claves SSH, tokens en la nube y carpetas personales fuera de peligro.',
      },
      {
        number: '03',
        title: 'El sandboxing manual suele venir con manual',
        body: 'Tu sistema ya trae muy buenos muros integrados (bubblewrap, seccomp, Seatbelt), pero configurarlos a mano no es el plan favorito de nadie para pasar la tarde.',
      },
    ],
    promiseEyebrow: 'Cómo ayuda Sandbox-It',
    promiseTitle: 'Protección sólida en tres pasos sencillos.',
    promiseSubtitle:
      'Sandbox-It se encarga de la parte pesada entre bastidores para que cualquiera aísle una app en menos de un minuto.',
    steps: [
      {
        number: '1',
        title: 'Elige una app',
        body: 'Selecciona una aplicación instalada o escribe un comando. Sandbox-It reconoce unas 21.500 apps automáticamente.',
      },
      {
        number: '2',
        title: 'Elige un nivel',
        body: 'Selecciona Estricto, Equilibrado o Abierto con un clic. Cada perfil mantiene la app funcionando y oculta lo que no necesita.',
      },
      {
        number: '3',
        title: 'Mantén el control',
        body: 'Ábrela con normalidad y mira los intentos bloqueados en vivo. Permite o niega con un clic — sin terminal.',
      },
    ],
    nextTitle: '¿Quieres ver cada pantalla de cerca?',
    nextBody:
      'Sigue la guía de 5 pasos para ver lo fácil que es añadir una app, elegir un perfil y revisar la actividad en tiempo real.',
    nextCta: 'Empezar la guía',
  },
  walkthrough: {
    eyebrow: 'Guía paso a paso',
    title: 'Cómo proteger cualquier app, paso a paso.',
    subtitle:
      'Una idea cada vez. Sin tecnicismos. Todo lo de abajo usa capturas reales de Sandbox-It.',
    progressAria: 'Pasos de la guía',
    progressItems: [
      { href: '#step-add', label: '1. Añadir' },
      { href: '#step-preset', label: '2. Perfil' },
      { href: '#step-tabs', label: '3. 7 pestañas' },
      { href: '#step-activity', label: '4. Actividad' },
      { href: '#step-launch', label: '5. Iniciar' },
    ],
    step1: {
      label: 'Paso 1 de 5',
      title: 'Añade cualquier app en segundos',
      body: 'Haz clic en Añadir, elige una app o comando y Sandbox-It completa la configuración recomendada. Su catálogo conoce unas 21.500 apps de Linux y macOS — y si añades un script nuevo, sugiere la categoría correcta.',
      switcherAria: 'Elegir ejemplo del asistente',
      catalogTab: 'Cualquier app (Catálogo)',
      inferenceTab: 'Agentes IA y modelos locales',
      catalogNote:
        'Las apps reconocidas saltan directamente a elegir el nivel de protección — sin reglas manuales.',
      inferenceNote:
        'En agentes de IA, Sandbox-It comprueba qué servidores locales tienes (Ollama, LM Studio, llama.cpp, vLLM, etc.) y permite solo los que elijas.',
      catalogShot: {
        alt: 'Asistente de Sandbox-It reconociendo una aplicación del catálogo y sugiriendo niveles de protección.',
        caption: 'El catálogo automático evita suposiciones y recomienda un punto de partida seguro.',
        windowTitle: 'Añadir aplicación — Catálogo',
      },
      inferenceShot: {
        alt: 'Paso de servidores de inferencia mostrando Ollama disponible y aviso de LM Studio.',
        caption: 'Permite únicamente los servidores de IA locales con los que puede hablar este agente.',
        windowTitle: 'Añadir aplicación — Servidores IA',
      },
    },
    step2: {
      label: 'Paso 2 de 5',
      title: 'Elige un nivel de protección en un clic',
      body: 'Cada categoría incluye perfiles listos: Estricto, Equilibrado o Abierto. Si cambias algo después, Sandbox-It muestra exactamente qué modificaste — y puedes guardarlo como perfil propio.',
      bullets: [
        '9 categorías y 23 perfiles integrados para navegadores, agentes de IA, chat, multimedia y herramientas CLI.',
        'Guarda cualquier ajuste como perfil reutilizable para esa categoría o para todas las apps.',
        'La pestaña Resumen muestra siempre en lenguaje sencillo qué está permitido ahora.',
      ],
      shot: {
        alt: 'Pestaña Resumen de Google Chrome con niveles de protección y etiqueta Personalizado.',
        caption: 'Resumen de Google Chrome: elige un perfil una vez o ajústalo y guarda el tuyo.',
        windowTitle: 'Resumen — Niveles de protección',
      },
    },
    step3: {
      label: 'Paso 3 de 5',
      title: 'Explora las 7 pestañas de configuración',
      body: 'Pulsa cualquier pestaña para ver qué controla. Cada una se ocupa de una sola parte del aislamiento para que nunca veas una pared gigante de ajustes.',
      appHeaderName: 'Claude Code',
      appHeaderSub: 'ai-agent · Perfil Local Coding',
      protectedBadge: 'Protegido',
      tablistAria: 'Pestañas de configuración de Sandbox-It',
      expertNoteTitle: 'Fácil por defecto — Modo experto cuando lo quieras',
      expertNoteBody:
        'Cada app tiene un interruptor de modo Experto desactivado por defecto. Actívalo solo para controles avanzados como nodos de dispositivo, puertos locales, sockets Unix o Mach lookup en macOS.',
      tabs: [
        {
          id: 'overview',
          label: 'Resumen',
          screenshot: 'tab-overview',
          summary: 'Una vista tranquila de lo que la app puede tocar, con perfiles en un clic.',
          points: [
            'Consulta carpetas, sitios web y hardware permitidos de un vistazo.',
            'Cambia entre perfiles integrados y personalizados con un clic.',
            'Detecta al instante si un perfil fue modificado o requiere atención.',
          ],
          screenshotMeta: {
            alt: 'Pestaña Resumen de Sandbox-It con tarjetas de resumen y perfiles.',
            caption: 'Resumen reúne toda la seguridad y los perfiles en un solo lugar.',
            windowTitle: 'Pestaña 1 — Resumen',
          },
        },
        {
          id: 'files',
          label: 'Archivos y carpetas',
          screenshot: 'tab-files',
          summary: 'Decide en qué carpetas puede leer o guardar archivos la aplicación.',
          points: [
            'Concede solo las carpetas necesarias, como un proyecto o Descargas.',
            'Mantén las carpetas sensibles fuera de límites para evitar cambios accidentales.',
            'La carpeta de configuración propia de la app se protege automáticamente.',
          ],
          screenshotMeta: {
            alt: 'Pestaña Archivos y carpetas con rutas permitidas y bloqueadas.',
            caption: 'Limita el acceso a carpetas concretas en lugar de toda tu carpeta personal.',
            windowTitle: 'Pestaña 2 — Archivos y carpetas',
          },
        },
        {
          id: 'network',
          label: 'Red',
          screenshot: 'tab-network',
          summary: 'Elige exactamente qué sitios web, direcciones y puertos puede contactar la app.',
          points: [
            'Permite dominios, comodines, reglas IPv4/IPv6 o host:puerto exactos.',
            'Internet abierto es siempre una elección explícita — nunca un comodín oculto.',
            'Los agentes de IA incluyen aquí la tarjeta de servidores locales de inferencia.',
          ],
          screenshotMeta: {
            alt: 'Pestaña Red con dominios permitidos y servidores locales de IA.',
            caption: 'Permite solo los sitios y servidores de modelos que la app necesita.',
            windowTitle: 'Pestaña 3 — Red',
          },
        },
        {
          id: 'hardware',
          label: 'Hardware y dispositivos',
          screenshot: 'tab-hardware',
          summary: 'Activa o desactiva pantalla, GPU, micrófono, cámara, portapapeles y terminal.',
          points: [
            'Mantén cámara y micrófono bloqueados hasta que los necesites para una llamada.',
            'Las funciones esenciales para abrir la app se protegen para evitar fallos.',
            'En macOS aparecen aquí opciones de Seatbelt como Apple Events y señales de proceso.',
          ],
          screenshotMeta: {
            alt: 'Pestaña Hardware con pantalla protegida e interruptores de audio, cámara y portapapeles.',
            caption: 'Interruptores claros para pantalla, sonido, cámara, GPU y portapapeles.',
            windowTitle: 'Pestaña 4 — Hardware y dispositivos',
          },
        },
        {
          id: 'credentials',
          label: 'Credenciales',
          screenshot: 'tab-credentials',
          summary: 'Guarda tus claves privadas, archivos de acceso y tokens bien fuera de la vista.',
          points: [
            'Bloquea o enmascara carpetas como ~/.ssh, ~/.aws y archivos de token por app.',
            'Mantén las variables de entorno secretas fuera de programas innecesarios.',
            'En macOS, el enmascaramiento de archivos pasa de forma segura a bloqueo.',
          ],
          screenshotMeta: {
            alt: 'Pestaña Credenciales ocultando claves SSH, AWS y variables secretas.',
            caption: 'Mantén contraseñas, claves SSH y tokens API invisibles para apps ajenas.',
            windowTitle: 'Pestaña 5 — Credenciales',
          },
        },
        {
          id: 'activity',
          label: 'Actividad',
          screenshot: 'tab-activity',
          summary: 'Observa cada intento bloqueado o permitido en vivo y decide con un clic.',
          points: [
            'Los eventos repetidos se agrupan en una fila ordenada con contador desplegable.',
            'Permite o bloquea sitios web al instante sin reiniciar la aplicación.',
            'Filtra rápido por palabra clave, tipo o servicios backend fallidos.',
          ],
          screenshotMeta: {
            alt: 'Pestaña Actividad con eventos bloqueados agrupados y botones Permitir y Denegar.',
            caption: 'Registros claros con botones de un clic para Permitir y Denegar, y concesiones de lectura/escritura para rutas bloqueadas.',
            windowTitle: 'Pestaña 6 — Actividad',
          },
        },
        {
          id: 'launch',
          label: 'Inicio',
          screenshot: 'tab-launch',
          summary: 'Controla cómo arranca la app: desde Sandbox-It o desde tu menú normal.',
          points: [
            'Configura la carpeta de trabajo y argumentos opcionales.',
            'Declara servicios backend para que se inicien dentro del mismo aislamiento.',
            'Instala o quita un lanzador nativo para tu menú de apps con un botón.',
          ],
          screenshotMeta: {
            alt: 'Pestaña Inicio con carpeta de trabajo, backend Ollama y lanzador instalado.',
            caption: 'Ábrela desde Sandbox-It o añade un acceso protegido a tu menú normal.',
            windowTitle: 'Pestaña 7 — Inicio',
          },
        },
      ],
    },
    step4: {
      label: 'Paso 4 de 5',
      title: 'Mira lo que intenta una app — y di sí o no',
      body: 'Sin errores misteriosos. Cuando una app pide un sitio o archivo que aún no está en su lista, aparece agrupado en la pestaña Actividad.',
      bullets: [
        'Permitir o Denegar sitios web actualiza la sesión en ejecución al instante.',
        'Las reglas de archivos se fijan al arrancar, así que permitir una carpeta ofrece un botón Reiniciar.',
        'Úsalo como modo aprendizaje: observa qué pide realmente la app y bloquea el resto.',
      ],
      safetyTitle: 'Prevención de fallos integrada',
      safetyBody:
        'Sandbox-It evita bloqueos accidentales: las funciones esenciales se protegen o advierten, y si una regla bloquea la carpeta propia de la app, se permite de forma segura y se avisa claramente.',
      shot: {
        alt: 'Pestaña Actividad con bloqueos agrupados y botones de acción rápida.',
        caption: 'Tú decides qué pasa — un botón sencillo cada vez.',
        windowTitle: 'Actividad — Revisión en vivo',
      },
    },
    step5: {
      label: 'Paso 5 de 5',
      title: 'Ábrela desde Sandbox-It — o tu menú normal',
      body: 'Una vez configurada, ni siquiera necesitas abrir Sandbox-It cada vez. Instala un lanzador nativo y ejecútala protegida desde tu menú en Linux o macOS.',
      bullets: [
        'Crea un acceso .desktop estándar en Linux/WSL2 y un paquete .app en ~/Applications en macOS.',
        'Guardia de instancia única: si la app ya corre sin protección, Sandbox-It pregunta si detenerla primero.',
        'Los backends declarados arrancan en el mismo entorno y la bandeja del sistema mantiene todo a mano.',
      ],
      shot: {
        alt: 'Pestaña Inicio mostrando backend declarado y lanzador nativo instalado.',
        caption: 'El mismo icono y menú — solo que protegida cada vez que la abres.',
        windowTitle: 'Inicio — Lanzadores y backends',
      },
    },
    nextTitle: '¿Listo para ver cómo protege tus datos?',
    nextBody:
      'Revisa qué bloquea Sandbox-It, sus límites reales y cómo se admite cada plataforma.',
    nextCta: 'Ver seguridad y funciones',
    skipToDownload: 'O ir directo a Descargar',
  },
  features: {
    eyebrow: 'Seguridad y funciones',
    title: 'Protección clara. Límites honestos.',
    subtitle:
      'Sandbox-It usa las reglas de aislamiento integradas de tu sistema — sin avisos molestos — y va de frente sobre lo que puede y no puede hacer.',
    protectsTitle: 'Tranquilidad para el día a día',
    protectsSubtitle:
      'Cuatro preocupaciones comunes que desaparecen cuando cada app solo ve lo que necesita.',
    pillars: [
      {
        title: 'Tus claves privadas siguen privadas',
        body: 'Mantén claves SSH, credenciales en la nube y tokens bien ocultos o enmascarados por app.',
        example: 'Ejemplo: un asistente de código edita tu proyecto sin ver ~/.ssh ni ~/.aws.',
      },
      {
        title: 'Sin llamadas sorpresa a casa',
        body: 'La red saliente usa listas claras por dominio y puerto. Internet abierto es siempre tu decisión.',
        example: 'Ejemplo: bloquea servidores de telemetría desconocidos manteniendo el sitio que usas.',
      },
      {
        title: 'Sin cambios de archivos por descuido',
        body: 'Si un agente de IA demasiado entusiasta o un paquete despistado toca otros archivos, el sistema dice amablemente que no.',
        example: 'Ejemplo: permite escribir en una sola carpeta de proyecto y protege el resto.',
      },
      {
        title: 'Cámara y micro solo con invitación',
        body: 'Cámara, micrófono, pantalla, GPU, portapapeles y terminal son sencillos interruptores.',
        example: 'Ejemplo: navega por la web con cámara y micrófono apagados.',
      },
    ],
    honestyTitle: 'Desarrollo temprano — transparente por diseño',
    honestyBody:
      'Sandbox-It es software experimental pre-1.0. Usa @bramvanoploo/sandbox-runtime (bubblewrap + seccomp en Linux/WSL2, Seatbelt en macOS) y hoy es un esfuerzo best-effort, no una barrera de alta seguridad.',
    honestyLimits: [
      'No protege frente a un kernel del sistema operativo comprometido.',
      'No sustituye un gestor de contraseñas o secretos dedicado.',
      'No aísla la propia ventana gráfica de Sandbox-It.',
      'Las reglas se aplican por app, no por cada subproceso individual.',
    ],
    builtInTitle: 'Todo lo demás incluido',
    builtInSubtitle: 'Automatización útil para olvidarte del mantenimiento manual.',
    highlights: [
      {
        title: 'Catálogo de ~21.500 apps',
        body: 'Reconocimiento inmediato de apps populares de Linux y macOS con categoría y perfil inicial.',
      },
      {
        title: 'Guardia de servidores IA',
        body: 'Comprueba Ollama, LM Studio, llama.cpp, vLLM y más — permite solo los puertos elegidos.',
      },
      {
        title: 'Prevención de fallos',
        body: 'Protege capacidades esenciales, mantiene accesibles las carpetas propias y avisa de errores.',
      },
      {
        title: 'Lanzadores nativos y backends',
        body: 'Ejecuta protegido desde tu menú normal con servicios auxiliares en el mismo aislamiento.',
      },
      {
        title: 'Bandeja e inicio automático',
        body: 'Supervisa sesiones activas desde la bandeja (con iconos por app opcionales) sin cierres accidentales.',
      },
      {
        title: 'Diagnóstico y actualizaciones',
        body: 'Comprobaciones integradas que explican dependencias faltantes y auto-actualizaciones firmadas.',
      },
    ],
    diagnosticsShot: {
      alt: 'Pantalla Sistema y diagnóstico mostrando estado de Linux, bubblewrap, socat, pantalla y audio.',
      caption: 'Sistema y diagnóstico revisa tu equipo y explica con claridad si falta algo.',
      windowTitle: 'Sistema y diagnóstico — Estado',
    },
    platformsTitle: 'Plataformas compatibles',
    platformsSubtitle: 'Una interfaz clara en Linux, WSL2 y macOS.',
    tableHeaders: {
      platform: 'Plataforma',
      engine: 'Motor de aislamiento',
      launchers: 'Lanzadores nativos',
      notes: 'Notas',
    },
    platforms: [
      {
        name: 'Linux (X11 / Wayland, todos los WM y DE)',
        engine: 'bubblewrap + seccomp',
        launchers: '.desktop en ~/.local/share/applications',
        notes: 'Requiere bwrap y socat; inicio automático XDG compatible.',
      },
      {
        name: 'WSL2 / WSLg',
        engine: 'bubblewrap + seccomp',
        launchers: 'Entradas .desktop',
        notes: 'Compatible con /mnt/wslg y /dev/dxg; servidores IA en Windows requieren su IP sin red espejo.',
      },
      {
        name: 'macOS (Apple Silicon e Intel)',
        engine: 'Seatbelt (sandbox-exec)',
        launchers: 'Wrapper .app en ~/Applications',
        notes: 'Binario universal; inicio vía LaunchAgent; aplican TCC y Gatekeeper.',
      },
    ],
    noWindowsNote: 'Windows nativo aún no es compatible (usa WSL2 / WSLg en Windows).',
    nextTitle: '¿Listo para probar Sandbox-It?',
    nextBody: 'Descarga la última versión para tu sistema y aísla tu primera app en alrededor de un minuto.',
    nextCta: 'Ir a Descargar',
  },
  download: {
    eyebrow: 'Descargar',
    title: 'Descarga Sandbox-It v{version}',
    subtitle:
      'Gratis, código abierto (GPL-2.0) y publicado directamente en GitHub Releases. Elige tu sistema abajo.',
    releaseBadge: 'Última versión: v{version}',
    licenseBadge: 'GPL-2.0 Código abierto',
    releaseNotesLink: 'Leer notas de la versión',
    tablistAria: 'Elige tu sistema operativo',
    tabs: {
      linux: 'Linux',
      macos: 'macOS',
      wsl2: 'WSL2 / WSLg',
    },
    recommendedBadge: 'Recomendado',
    autoUpdatesNote: 'Admite actualizaciones automáticas firmadas',
    linux: {
      appImageTitle: 'AppImage (x86_64)',
      appImageBody:
        'Funciona en casi cualquier distribución Linux sin instalador. La mejor opción si quieres actualizaciones automáticas.',
      appImageButton: 'Descargar AppImage',
      appImageMeta: 'Solo x86_64 · Actualizaciones firmadas',
      debTitle: 'Debian / Ubuntu (.deb)',
      debBody: 'Paquete nativo para Ubuntu, Debian, Linux Mint, Pop!_OS y derivados.',
      rpmTitle: 'Fedora / RHEL (.rpm)',
      rpmBody: 'Paquete nativo para Fedora, openSUSE y distribuciones basadas en RPM.',
      x64Label: 'Descargar x86_64',
      arm64Label: 'Descargar ARM64',
      depsTitle: 'Dependencias en Linux',
      depsBody:
        'Asegúrate de tener instalados bubblewrap (bwrap) y socat. Si falta alguno, Sistema y diagnóstico te avisará enseguida.',
    },
    macos: {
      dmgTitle: 'Instalador universal (.dmg)',
      dmgBody:
        'Una sola descarga para Apple Silicon (serie M) e Intel. Arrastra Sandbox-It a Aplicaciones y ábrelo.',
      dmgButton: 'Descargar .dmg universal',
      dmgMeta: 'Apple Silicon e Intel · Actualizaciones firmadas',
      noteTitle: 'Nota para macOS',
      noteBody:
        'Usa Seatbelt (sandbox-exec) integrado en macOS y crea lanzadores .app en ~/Applications. Aplican los avisos TCC y Gatekeeper.',
    },
    wsl2: {
      title: 'Ejecutar en WSL2 / WSLg',
      body: 'Instala el paquete Linux .deb o el AppImage x86_64 dentro de tu distribución WSL2. Compatible con /mnt/wslg y /dev/dxg.',
      debX64Button: '.deb (x86_64)',
      debArm64Button: '.deb (ARM64)',
      appImageButton: 'AppImage (x86_64)',
      noteTitle: 'Conectar con servidores IA en Windows',
      noteBody:
        'Si Ollama o LM Studio corre en Windows en vez de dentro de WSL2, permite la IP de Windows salvo que tengas red espejo.',
    },
    allAssetsLink: 'Ver todos los archivos y firmas en GitHub',
    firstMinuteTitle: 'Tus primeros 60 segundos',
    firstMinuteSteps: [
      {
        number: '1',
        title: 'Instala y abre Sandbox-It',
        body: 'Inicia Sandbox-It y echa un vistazo a Sistema y diagnóstico si quieres confirmar que todo está listo.',
      },
      {
        number: '2',
        title: 'Pulsa Añadir y elige una app',
        body: 'El catálogo reconoce apps populares automáticamente y sugiere un perfil equilibrado en un clic.',
      },
      {
        number: '3',
        title: 'Inicia — o crea un acceso en el menú',
        body: 'Pulsa Iniciar para ver la actividad en vivo o instala un lanzador para tu menú de apps.',
      },
    ],
    linksTitle: 'Enlaces útiles',
    links: {
      github: 'Código fuente en GitHub',
      usage: 'Guía de uso',
      architecture: 'Cómo funciona por dentro',
      runtime: 'Motor sandbox-runtime',
    },
  },
};
