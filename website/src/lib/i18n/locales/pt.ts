import type { Messages } from '../types';

export const pt: Messages = {
  meta: {
    description:
      'O Sandbox-It oferece controle simples com um clique sobre o que seus aplicativos e agentes de IA podem acessar no Linux, WSL2 e macOS.',
    titles: {
      home: 'Sandbox-It — Sandboxing simples para apps e agentes de IA',
      walkthrough: 'Guia passo a passo — Sandbox-It',
      features: 'Segurança e recursos — Sandbox-It',
      download: 'Baixar — Sandbox-It',
    },
  },
  common: {
    skipToContent: 'Pular para o conteúdo principal',
    brandLabel: 'Página inicial do Sandbox-It',
    zoomHint: 'Clique para ampliar',
    closeLightbox: 'Fechar captura ampliada',
    openMenu: 'Abrir menu de navegação',
    closeMenu: 'Fechar menu de navegação',
    switchToLight: 'Mudar para tema claro',
    switchToDark: 'Mudar para tema escuro',
    languageLabel: 'Idioma',
    nextStepLabel: 'Próximo passo',
    backToTop: 'Voltar ao topo',
    badgeVersion: 'v{version}',
  },
  splash: {
    ariaLabel: 'Carregando Sandbox-It',
    caption: 'Carregando Sandbox-It…',
    skipHint: 'Clique em qualquer lugar para pular',
  },
  earlyDev: {
    badge: 'Desenvolvimento inicial e ativo',
    splashLabel: 'Desenvolvimento inicial e ativo — espere bugs e recursos ausentes',
    bannerText:
      'O Sandbox-It está em desenvolvimento inicial e ativo. Ele certamente contém bugs, imperfeições e funcionalidades ausentes — use com cuidado.',
  },
  nav: {
    primaryAria: 'Navegação principal',
    home: 'Início',
    walkthrough: 'Guia',
    features: 'Recursos',
    download: 'Baixar',
    downloadCta: 'Baixar',
  },
  footer: {
    tagline:
      'Isolamento simples em um clique para Linux, WSL2 e macOS. Criado para manter seus arquivos, contas e privacidade em suas mãos.',
    replayIntro: 'Rever introdução',
    github: 'GitHub',
    docs: 'Documentação',
    engine: 'sandbox-runtime',
    license: 'Licença GPL-2.0',
  },
  home: {
    badge: 'v{version} · Linux, WSL2 & macOS',
    title: 'Decida o que seus apps — e agentes de IA — podem alcançar.',
    subtitle:
      'Apps podem ser um pouco curiosos, e assistentes de IA adoram explorar por conta própria. O Sandbox-It dá a cada um um espaço organizado com apenas as pastas, sites e dispositivos que você aprovar.',
    primaryCta: 'Ver o guia passo a passo',
    secondaryCta: 'Baixar v{version}',
    heroScreenshot: {
      alt: 'Janela principal do Sandbox-It mostrando o Claude Code rodando protegido em uma sandbox.',
      caption: 'Claude Code protegido dentro do Sandbox-It — sem comandos para decorar.',
      windowTitle: 'Sandbox-It — Sessão protegida',
    },
    problemEyebrow: 'Por que isolar?',
    problemTitle: 'Seus apps não precisam das chaves da casa toda.',
    problemSubtitle:
      'Um app de chat ou assistente de código precisa só de algumas pastas e sites — não do seu computador inteiro.',
    problems: [
      {
        number: '01',
        title: 'Apps comuns são um pouco curiosos demais',
        body: 'Por padrão, a maioria dos programas consegue espiar seus documentos, perfis de navegador e senhas salvas — mesmo sem motivo.',
      },
      {
        number: '02',
        title: 'Assistentes de IA são animados — às vezes demais',
        body: 'Agentes de código leem arquivos, rodam comandos e improvisam. Um espaço claro mantém suas chaves SSH, tokens na nuvem e pastas pessoais fora de perigo.',
      },
      {
        number: '03',
        title: 'Sandboxing no sistema costuma exigir manual',
        body: 'Seu sistema já tem ótimas barreiras integradas (bubblewrap, seccomp, Seatbelt), mas configurar tudo na mão não é a tarde favorita de ninguém.',
      },
    ],
    promiseEyebrow: 'Como o Sandbox-It ajuda',
    promiseTitle: 'Proteção sólida em três passos simples.',
    promiseSubtitle:
      'O Sandbox-It faz a parte trabalhosa nos bastidores para que qualquer pessoa isole um app em menos de um minuto.',
    steps: [
      {
        number: '1',
        title: 'Escolha um app',
        body: 'Selecione um aplicativo instalado ou digite um comando. O Sandbox-It reconhece cerca de 21.500 apps automaticamente.',
      },
      {
        number: '2',
        title: 'Escolha um nível',
        body: 'Selecione Estrito, Equilibrado ou Aberto em um clique. Cada perfil mantém o app funcionando enquanto esconde o que não precisa.',
      },
      {
        number: '3',
        title: 'Mantenha o controle',
        body: 'Inicie normalmente e veja tentativas bloqueadas ao vivo. Permita ou bloqueie com um clique — sem terminal.',
      },
    ],
    nextTitle: 'Quer ver cada tela de perto?',
    nextBody:
      'Siga o guia de 5 passos para ver como é fácil adicionar um app, escolher um perfil e acompanhar a atividade ao vivo.',
    nextCta: 'Iniciar o guia',
  },
  walkthrough: {
    eyebrow: 'Guia passo a passo',
    title: 'Como proteger qualquer app, passo a passo.',
    subtitle:
      'Uma ideia por vez. Sem jargão técnico. Tudo abaixo usa capturas reais do Sandbox-It.',
    progressAria: 'Passos do guia',
    progressItems: [
      { href: '#step-add', label: '1. Adicionar' },
      { href: '#step-preset', label: '2. Perfil' },
      { href: '#step-tabs', label: '3. 7 abas' },
      { href: '#step-activity', label: '4. Atividade' },
      { href: '#step-launch', label: '5. Iniciar' },
    ],
    step1: {
      label: 'Passo 1 de 5',
      title: 'Adicione qualquer app em segundos',
      body: 'Clique em Adicionar, escolha um app ou comando e o Sandbox-It preenche os padrões inteligentes. Seu catálogo conhece cerca de 21.500 apps Linux e macOS — e sugere a categoria certa para novos scripts.',
      switcherAria: 'Escolher exemplo do assistente',
      catalogTab: 'Qualquer app (Catálogo)',
      inferenceTab: 'Agentes IA e modelos locais',
      catalogNote:
        'Apps reconhecidos pulam direto para a escolha de proteção — sem regras manuais.',
      inferenceNote:
        'Para agentes de IA, o Sandbox-It verifica quais servidores locais existem (Ollama, LM Studio, llama.cpp, vLLM e mais) e libera apenas os escolhidos.',
      catalogShot: {
        alt: 'Assistente do Sandbox-It reconhecendo um app pelo catálogo e sugerindo perfis.',
        caption: 'O reconhecimento automático elimina dúvidas e recomenda um início seguro.',
        windowTitle: 'Adicionar app — Catálogo',
      },
      inferenceShot: {
        alt: 'Etapa de servidores de inferência mostrando Ollama acessível e dica do LM Studio.',
        caption: 'Permita somente os servidores de IA locais que este agente pode acessar.',
        windowTitle: 'Adicionar app — Servidores de IA',
      },
    },
    step2: {
      label: 'Passo 2 de 5',
      title: 'Escolha um nível de proteção em um clique',
      body: 'Cada categoria traz perfis prontos: Estrito, Equilibrado ou Aberto. Se alterar algo depois, o Sandbox-It destaca exatamente o que mudou — e permite salvar seu próprio perfil.',
      bullets: [
        '9 categorias e 23 perfis integrados para navegadores, agentes IA, chat, mídia e CLI.',
        'Salve qualquer configuração ajustada como perfil reutilizável.',
        'A aba Visão geral mostra sempre de forma simples o que está liberado agora.',
      ],
      shot: {
        alt: 'Aba Visão geral do Google Chrome com perfis de proteção e marca Personalizado.',
        caption: 'Visão geral do Google Chrome: escolha um perfil ou ajuste e salve o seu.',
        windowTitle: 'Visão geral — Níveis de proteção',
      },
    },
    step3: {
      label: 'Passo 3 de 5',
      title: 'Explore todas as 7 abas',
      body: 'Clique em qualquer aba para ver o que ela controla. Cada uma cuida de uma parte clara da sandbox, sem uma parede gigante de ajustes.',
      appHeaderName: 'Claude Code',
      appHeaderSub: 'ai-agent · Perfil Local Coding',
      protectedBadge: 'Protegido',
      tablistAria: 'Abas de configuração do Sandbox-It',
      expertNoteTitle: 'Simples por padrão — Modo especialista quando quiser',
      expertNoteBody:
        'Cada app tem o modo Especialista desligado por padrão. Ative apenas para recursos avançados como nós de dispositivo, portas locais, sockets Unix ou Mach lookup no macOS.',
      tabs: [
        {
          id: 'overview',
          label: 'Visão geral',
          screenshot: 'tab-overview',
          summary: 'Um resumo calmo do que o app pode acessar, com perfis em um clique.',
          points: [
            'Veja pastas, sites e hardware liberados de relance.',
            'Alterne entre perfis integrados e personalizados em um clique.',
            'Perceba imediatamente se um perfil foi modificado ou pede atenção.',
          ],
          screenshotMeta: {
            alt: 'Aba Visão geral com cartões de resumo e perfis.',
            caption: 'A Visão geral reúne segurança e perfis em um só lugar organizado.',
            windowTitle: 'Aba 1 — Visão geral',
          },
        },
        {
          id: 'files',
          label: 'Arquivos e pastas',
          screenshot: 'tab-files',
          summary: 'Decida quais pastas o app pode ler ou onde pode salvar arquivos.',
          points: [
            'Libere só as pastas necessárias, como um projeto ou Downloads.',
            'Mantenha pastas sensíveis fora de alcance para evitar alterações acidentais.',
            'A pasta de configuração própria do app fica protegida automaticamente.',
          ],
          screenshotMeta: {
            alt: 'Aba Arquivos e pastas com caminhos permitidos e bloqueados.',
            caption: 'Limite o acesso a pastas específicas em vez de toda a sua pasta pessoal.',
            windowTitle: 'Aba 2 — Arquivos e pastas',
          },
        },
        {
          id: 'network',
          label: 'Rede',
          screenshot: 'tab-network',
          summary: 'Escolha exatamente quais sites, endereços e portas o app pode acessar.',
          points: [
            'Permita domínios, curingas, regras IPv4/IPv6 ou host:porta exatos.',
            'Internet aberta é sempre uma escolha explícita — nunca um curinga oculto.',
            'Agentes de IA mostram aqui os servidores locais de inferência.',
          ],
          screenshotMeta: {
            alt: 'Aba Rede com domínios permitidos e servidores locais de IA.',
            caption: 'Libere apenas os sites e servidores necessários ao app.',
            windowTitle: 'Aba 3 — Rede',
          },
        },
        {
          id: 'hardware',
          label: 'Hardware e dispositivos',
          screenshot: 'tab-hardware',
          summary: 'Ligue ou desligue tela, GPU, microfone, câmera, área de transferência e terminal.',
          points: [
            'Mantenha câmera e microfone bloqueados até precisar em uma chamada.',
            'Recursos essenciais ficam protegidos para o app não travar.',
            'No macOS, opções do Seatbelt como Apple Events aparecem aqui.',
          ],
          screenshotMeta: {
            alt: 'Aba Hardware com tela protegida e controles de áudio, câmera e área de transferência.',
            caption: 'Interruptores claros para tela, áudio, câmera, GPU e área de transferência.',
            windowTitle: 'Aba 4 — Hardware e dispositivos',
          },
        },
        {
          id: 'credentials',
          label: 'Credenciais',
          screenshot: 'tab-credentials',
          summary: 'Deixe chaves secretas, arquivos de login e tokens bem guardados fora de vista.',
          points: [
            'Bloqueie ou mascare ~/.ssh, ~/.aws e arquivos de token por aplicativo.',
            'Mantenha variáveis secretas fora de programas que não precisam delas.',
            'No macOS, o mascaramento de arquivos vira bloqueio seguro automaticamente.',
          ],
          screenshotMeta: {
            alt: 'Aba Credenciais ocultando chaves SSH, AWS e tokens.',
            caption: 'Mantenha senhas, chaves SSH e tokens API invisíveis.',
            windowTitle: 'Aba 5 — Credenciais',
          },
        },
        {
          id: 'activity',
          label: 'Atividade',
          screenshot: 'tab-activity',
          summary: 'Acompanhe cada tentativa bloqueada ou permitida ao vivo e decida em um clique.',
          points: [
            'Eventos repetidos são agrupados em uma linha com contador expansível.',
            'Permita ou bloqueie sites na hora, sem reiniciar o app.',
            'Filtre rápido por palavra-chave, tipo ou serviços backend com falha.',
          ],
          screenshotMeta: {
            alt: 'Aba Atividade com eventos bloqueados agrupados e botões Permitir e Negar.',
            caption: 'Registros legíveis com botões diretos para Permitir e Negar, e concessões de leitura/escritura para caminhos bloqueados.',
            windowTitle: 'Aba 6 — Atividade',
          },
        },
        {
          id: 'launch',
          label: 'Iniciar',
          screenshot: 'tab-launch',
          summary: 'Controle como o app inicia — pelo Sandbox-It ou pelo menu do sistema.',
          points: [
            'Defina a pasta de trabalho e argumentos opcionais.',
            'Declare serviços backend para rodar dentro da mesma sandbox.',
            'Instale ou remova um atalho nativo do menu com um botão.',
          ],
          screenshotMeta: {
            alt: 'Aba Iniciar com pasta de trabalho, backend Ollama e atalho instalado.',
            caption: 'Inicie pelo Sandbox-It ou adicione um atalho protegido ao menu normal.',
            windowTitle: 'Aba 7 — Iniciar',
          },
        },
      ],
    },
    step4: {
      label: 'Passo 4 de 5',
      title: 'Veja o que o app tenta fazer — e diga sim ou não',
      body: 'Sem erros misteriosos. Quando um app pede um site ou arquivo que ainda não está na lista, tudo aparece agrupado na aba Atividade.',
      bullets: [
        'Permitir ou Negar atualiza regras de sites ao vivo durante a sessão.',
        'Regras de arquivos são definidas na inicialização: liberar uma pasta oferece um botão Reiniciar.',
        'Use como modo aprendizado: veja o que o app pede de verdade e feche todo o resto.',
      ],
      safetyTitle: 'Prevenção de travamentos integrada',
      safetyBody:
        'O Sandbox-It evita bloqueios acidentais: protege recursos essenciais e, se uma regra bloquear a pasta própria do app, libera com segurança e avisa claramente.',
      shot: {
        alt: 'Aba Atividade com bloqueios agrupados e ações de um clique.',
        caption: 'Você decide o que passa — um botão simples de cada vez.',
        windowTitle: 'Atividade — Revisão ao vivo',
      },
    },
    step5: {
      label: 'Passo 5 de 5',
      title: 'Abra pelo Sandbox-It — ou pelo menu normal',
      body: 'Depois de configurar, você nem precisa abrir o Sandbox-It toda vez. Instale um atalho nativo e abra o app protegido pelo menu no Linux ou macOS.',
      bullets: [
        'Cria arquivos .desktop no Linux/WSL2 e pacotes .app em ~/Applications no macOS.',
        'Guarda de instância única: se o app já rodar sem proteção, o Sandbox-It pergunta se pode pará-lo antes.',
        'Serviços backend iniciam na mesma sandbox e a bandeja do sistema mantém tudo à mão.',
      ],
      shot: {
        alt: 'Aba Iniciar mostrando backend declarado e atalho nativo instalado.',
        caption: 'Mesmo ícone, mesmo menu — apenas protegido toda vez que você abre.',
        windowTitle: 'Iniciar — Atalhos nativos e backends',
      },
    },
    nextTitle: 'Pronto para ver como a segurança funciona?',
    nextBody:
      'Confira contra o que o Sandbox-It protege, seus limites honestos e as plataformas suportadas.',
    nextCta: 'Ver segurança e recursos',
    skipToDownload: 'Ou pule direto para Baixar',
  },
  features: {
    eyebrow: 'Segurança e recursos',
    title: 'Proteção clara. Limites honestos.',
    subtitle:
      'O Sandbox-It usa as regras de sandbox integradas do seu sistema — sem avisos chatos — e é transparente sobre o que pode e não pode fazer.',
    protectsTitle: 'Tranquilidade no dia a dia',
    protectsSubtitle:
      'Quatro preocupações comuns que somem quando cada app vê apenas o necessário.',
    pillars: [
      {
        title: 'Chaves privadas seguem privadas',
        body: 'Mantenha chaves SSH, acessos na nuvem e tokens discretamente ocultos ou mascarados por app.',
        example: 'Exemplo: um assistente de código edita seu projeto sem nunca ver ~/.ssh ou ~/.aws.',
      },
      {
        title: 'Sem ligações surpresa para casa',
        body: 'A rede de saída usa listas claras por domínio e porta. Internet aberta é sempre sua escolha.',
        example: 'Exemplo: bloqueie servidores de telemetria mantendo o site que você realmente usa.',
      },
      {
        title: 'Sem edições fora do lugar',
        body: 'Se um agente de IA empolgado demais ou um pacote tentar mexer em outros arquivos, o sistema diz educadamente que não.',
        example: 'Exemplo: permita escrita só em uma pasta de projeto e proteja o resto.',
      },
      {
        title: 'Câmera e microfone só se convidados',
        body: 'Câmera, microfone, tela, GPU, área de transferência e terminal são escolhas simples.',
        example: 'Exemplo: navegue na web com câmera e microfone desligados.',
      },
    ],
    honestyTitle: 'Desenvolvimento inicial — transparente por padrão',
    honestyBody:
      'O Sandbox-It é software experimental pré-1.0. Usa @bramvanoploo/sandbox-runtime (bubblewrap + seccomp no Linux/WSL2, Seatbelt no macOS) e hoje é best-effort.',
    honestyLimits: [
      'Não protege contra um kernel do sistema operacional comprometido.',
      'Não substitui um gerenciador de senhas ou segredos dedicado.',
      'Não isola a própria janela gráfica do Sandbox-It.',
      'As regras valem por app, não por subprocesso individual.',
    ],
    builtInTitle: 'Tudo o mais já incluído',
    builtInSubtitle: 'Automação prática que elimina a manutenção manual.',
    highlights: [
      {
        title: 'Catálogo de ~21.500 apps',
        body: 'Reconhecimento imediato dos apps Linux e macOS populares com perfil inicial adequado.',
      },
      {
        title: 'Proteção de servidores IA locais',
        body: 'Testa Ollama, LM Studio, llama.cpp, vLLM e mais — libera só os endereços escolhidos.',
      },
      {
        title: 'Prevenção de travamentos',
        body: 'Protege recursos essenciais, mantém pastas próprias acessíveis e avisa erros.',
      },
      {
        title: 'Atalhos nativos e backends',
        body: 'Inicie protegido pelo menu normal com serviços auxiliares na mesma sandbox.',
      },
      {
        title: 'Bandeja e início automático',
        body: 'Acompanhe sessões ativas na bandeja (com ícones opcionais por app) sem fechamentos acidentais.',
      },
      {
        title: 'Diagnóstico e atualizações assinadas',
        body: 'Verificações integradas explicam dependências faltantes com auto-atualização em AppImage e macOS .app.',
      },
    ],
    diagnosticsShot: {
      alt: 'Tela Sistema e diagnóstico com status do Linux, bubblewrap, socat, tela e áudio.',
      caption: 'Sistema e diagnóstico verifica seu computador e explica claramente se algo estiver faltando.',
      windowTitle: 'Sistema e diagnóstico — Verificação',
    },
    platformsTitle: 'Plataformas suportadas',
    platformsSubtitle: 'Uma interface calma no Linux, WSL2 e macOS.',
    tableHeaders: {
      platform: 'Plataforma',
      engine: 'Motor de sandbox',
      launchers: 'Atalhos nativos',
      notes: 'Notas',
    },
    platforms: [
      {
        name: 'Linux (X11 / Wayland, todos os WMs e DEs)',
        engine: 'bubblewrap + seccomp',
        launchers: '.desktop em ~/.local/share/applications',
        notes: 'Requer bwrap e socat; autostart XDG suportado.',
      },
      {
        name: 'WSL2 / WSLg',
        engine: 'bubblewrap + seccomp',
        launchers: 'Entradas .desktop',
        notes: 'Suporta /mnt/wslg e /dev/dxg; servidores IA no Windows precisam do IP do host sem rede espelhada.',
      },
      {
        name: 'macOS (Apple Silicon & Intel)',
        engine: 'Seatbelt (sandbox-exec)',
        launchers: 'Wrapper .app em ~/Applications',
        notes: 'Binário universal; LaunchAgent; TCC e Gatekeeper se aplicam.',
      },
    ],
    noWindowsNote: 'Windows nativo ainda não é suportado (use WSL2 / WSLg no Windows).',
    nextTitle: 'Pronto para testar o Sandbox-It?',
    nextBody: 'Baixe a última versão para o seu sistema e isole seu primeiro app em cerca de um minuto.',
    nextCta: 'Ir para Baixar',
  },
  download: {
    eyebrow: 'Baixar',
    title: 'Obtenha o Sandbox-It v{version}',
    subtitle:
      'Gratuito, código aberto (GPL-2.0) e publicado direto no GitHub Releases. Escolha seu sistema abaixo.',
    releaseBadge: 'Versão mais recente: v{version}',
    licenseBadge: 'GPL-2.0 Código aberto',
    releaseNotesLink: 'Ler notas da versão',
    tablistAria: 'Escolha seu sistema operacional',
    tabs: {
      linux: 'Linux',
      macos: 'macOS',
      wsl2: 'WSL2 / WSLg',
    },
    recommendedBadge: 'Recomendado',
    autoUpdatesNote: 'Suporta atualizações automáticas assinadas',
    linux: {
      appImageTitle: 'AppImage (x86_64)',
      appImageBody:
        'Funciona em quase todas as distribuições Linux sem instalação. Melhor opção para atualizações automáticas.',
      appImageButton: 'Baixar AppImage',
      appImageMeta: 'Apenas x86_64 · Atualizações assinadas',
      debTitle: 'Debian / Ubuntu (.deb)',
      debBody: 'Pacote nativo para Ubuntu, Debian, Linux Mint, Pop!_OS e derivados.',
      rpmTitle: 'Fedora / RHEL (.rpm)',
      rpmBody: 'Pacote nativo para Fedora, openSUSE e distribuições baseadas em RPM.',
      x64Label: 'Baixar x86_64',
      arm64Label: 'Baixar ARM64',
      depsTitle: 'Dependências do Linux',
      depsBody:
        'Certifique-se de ter bubblewrap (bwrap) e socat instalados. Se faltar algo, Sistema e diagnóstico avisa na hora.',
    },
    macos: {
      dmgTitle: 'Instalador universal (.dmg)',
      dmgBody:
        'Um único download para Apple Silicon (série M) e Intel. Arraste o Sandbox-It para Aplicativos e abra.',
      dmgButton: 'Baixar .dmg universal',
      dmgMeta: 'Apple Silicon & Intel · Atualizações assinadas',
      noteTitle: 'Nota para macOS',
      noteBody:
        'Usa Seatbelt (sandbox-exec) integrado ao macOS e cria atalhos .app em ~/Applications. TCC e Gatekeeper se aplicam.',
    },
    wsl2: {
      title: 'Usando no WSL2 / WSLg',
      body: 'Instale o pacote Linux .deb ou o AppImage x86_64 na sua distribuição WSL2. Suporta /mnt/wslg e /dev/dxg.',
      debX64Button: '.deb (x86_64)',
      debArm64Button: '.deb (ARM64)',
      appImageButton: 'AppImage (x86_64)',
      noteTitle: 'Conectando a servidores de IA no Windows',
      noteBody:
        'Se o Ollama ou LM Studio rodar no Windows em vez do WSL2, libere o IP do Windows caso a rede espelhada não esteja ativa.',
    },
    allAssetsLink: 'Ver todos os arquivos e assinaturas no GitHub',
    firstMinuteTitle: 'Seus primeiros 60 segundos',
    firstMinuteSteps: [
      {
        number: '1',
        title: 'Instale e abra o Sandbox-It',
        body: 'Inicie o Sandbox-It e confira Sistema e diagnóstico para ter certeza de que está tudo pronto.',
      },
      {
        number: '2',
        title: 'Clique em Adicionar e escolha um app',
        body: 'O catálogo reconhece apps populares automaticamente e sugere um perfil equilibrado.',
      },
      {
        number: '3',
        title: 'Inicie — ou crie um atalho no menu',
        body: 'Clique em Iniciar para ver ao vivo ou instale um atalho para o menu de apps.',
      },
    ],
    linksTitle: 'Links úteis',
    links: {
      github: 'Código-fonte no GitHub',
      usage: 'Guia de uso',
      architecture: 'Como funciona por dentro',
      runtime: 'Motor sandbox-runtime',
    },
  },
};
