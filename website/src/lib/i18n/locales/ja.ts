import type { Messages } from '../types';

export const ja: Messages = {
  meta: {
    description:
      'Sandbox-It は、Linux・WSL2・macOS 上でアプリや AI エージェントがアクセスできる範囲をワンクリックで簡単に管理できるツールです。',
    titles: {
      home: 'Sandbox-It — アプリと AI エージェントのシンプルなサンドボックス',
      walkthrough: '使い方ガイド — Sandbox-It',
      features: '安全性と機能 — Sandbox-It',
      download: 'ダウンロード — Sandbox-It',
    },
  },
  common: {
    skipToContent: 'メインコンテンツへスキップ',
    brandLabel: 'Sandbox-It ホーム',
    zoomHint: 'クリックして拡大',
    closeLightbox: '拡大画像を閉じる',
    openMenu: 'メニューを開く',
    closeMenu: 'メニューを閉じる',
    switchToLight: 'ライトテーマに切り替え',
    switchToDark: 'ダークテーマに切り替え',
    languageLabel: '言語',
    nextStepLabel: '次のステップ',
    backToTop: '先頭へ戻る',
    badgeVersion: 'v{version}',
  },
  splash: {
    ariaLabel: 'Sandbox-It を読み込み中',
    caption: 'Sandbox-It を読み込み中…',
    skipHint: 'クリックでスキップ',
  },
  earlyDev: {
    badge: '早期・活発な開発中',
    splashLabel: '早期・活発な開発中 — バグや未実装の機能があります',
    bannerText:
      'Sandbox-It は初期の活発な開発段階にあります。確実にバグや荒い部分、未実装の機能が含まれています — 注意してご利用ください。',
  },
  nav: {
    primaryAria: 'メインナビゲーション',
    home: 'ホーム',
    walkthrough: 'ガイド',
    features: '機能',
    download: 'ダウンロード',
    downloadCta: 'ダウンロード',
  },
  footer: {
    tagline:
      'Linux・WSL2・macOS 向けの落ち着いたワンクリック・サンドボックス。ファイルやアカウント、プライバシーを自分の手元に取り戻します。',
    replayIntro: 'イントロをもう一度見る',
    github: 'GitHub',
    docs: 'ドキュメント',
    engine: 'sandbox-runtime',
    license: 'GPL-2.0 ライセンス',
  },
  home: {
    badge: 'v{version} · Linux, WSL2 & macOS',
    title: 'アプリや AI エージェントが届く範囲を、自分で決めよう。',
    subtitle:
      'アプリは意外と好奇心旺盛で、AI アシスタントはあちこち歩き回るのが大好き。Sandbox-It は各アプリに整った作業部屋を用意し、OK を出したフォルダ・サイト・機器だけを渡します。',
    primaryCta: 'ガイドを見る',
    secondaryCta: 'v{version} をダウンロード',
    heroScreenshot: {
      alt: '保護されたサンドボックス内で Claude Code が動作している Sandbox-It のメイン画面。',
      caption: 'Claude Code を Sandbox-It 内で安全に実行 — 難しいコマンドは不要です。',
      windowTitle: 'Sandbox-It — 保護されたセッション',
    },
    problemEyebrow: 'なぜサンドボックス？',
    problemTitle: 'アプリに家じゅうの鍵を渡す必要はありません。',
    problemSubtitle:
      'チャットアプリやコード支援ツールに必要なのは、いくつかのフォルダとサイトだけ。パソコン全体ではありません。',
    problems: [
      {
        number: '01',
        title: '普段のアプリもちょっと覗きすぎ',
        body: '標準では、ほとんどのアプリが個人書類やブラウザ情報、保存済みログインを見ることができます — 用事がなくても。',
      },
      {
        number: '02',
        title: 'AI アシスタントは頑張り屋 — 時々やりすぎ',
        body: 'コーディング用 AI はファイルを読み、コマンドを実行し、機転を利かせます。作業範囲を明確にしておけば、SSH 鍵やクラウドトークン、個人フォルダは安心です。',
      },
      {
        number: '03',
        title: 'OS の隔離設定は分厚い説明書みたい',
        body: 'OS には優秀な壁（bubblewrap、seccomp、Seatbelt）が備わっていますが、手作業で設定するのを楽しい午後と呼ぶ人はいません。',
      },
    ],
    promiseEyebrow: 'Sandbox-It の仕組み',
    promiseTitle: '確かな保護を、たった 3 つの簡単なステップで。',
    promiseSubtitle:
      'ややこしい設定は裏側で自動的に行われるため、誰でも 1 分以内にアプリをサンドボックス化できます。',
    steps: [
      {
        number: '1',
        title: 'アプリを選ぶ',
        body: 'インストール済みのアプリを選ぶかコマンドを入力するだけ。約 21,500 件のアプリを自動認識します。',
      },
      {
        number: '2',
        title: '保護レベルを選ぶ',
        body: 'ワンクリックで「厳格」「バランス」「オープン」を選択。必要な動作は保ったまま余計なアクセスを隠します。',
      },
      {
        number: '3',
        title: 'コントロールを保つ',
        body: '普段通り起動し、ブロックされた通信やファイルをリアルタイムで確認。ワンクリックで許可・拒否できます。',
      },
    ],
    nextTitle: 'すべての画面をじっくり見ますか？',
    nextBody:
      '5 ステップのガイドで、アプリ追加・プリセット選択・アクティビティ確認の流れを体験できます。',
    nextCta: 'ガイドを始める',
  },
  walkthrough: {
    eyebrow: 'ステップガイド',
    title: 'アプリを安全に隔離する手順。',
    subtitle:
      '一度にひとつのアイデアだけ。専門用語なし。下の画像はすべて実際の Sandbox-It の画面です。',
    progressAria: 'ガイドのステップ',
    progressItems: [
      { href: '#step-add', label: '1. 追加' },
      { href: '#step-preset', label: '2. レベル' },
      { href: '#step-tabs', label: '3. 7 タブ' },
      { href: '#step-activity', label: '4. 履歴' },
      { href: '#step-launch', label: '5. 起動' },
    ],
    step1: {
      label: 'ステップ 1 / 5',
      title: '数秒でアプリを追加',
      body: '「追加」を押してアプリやコマンドを選ぶだけで、安全な初期設定が自動で入ります。約 21,500 件の Linux / macOS アプリを収録し、自作スクリプトにも最適なカテゴリを提案します。',
      switcherAria: 'ウィザードの例を切り替え',
      catalogTab: '一般アプリ（カタログ）',
      inferenceTab: 'AI エージェント & ローカルモデル',
      catalogNote:
        '認識されたアプリは手動設定なしで保護レベルの選択へすぐ進めます。',
      inferenceNote:
        'AI エージェントでは Ollama、LM Studio、llama.cpp、vLLM などのローカルサーバーを確認し、選んだ接続先だけを許可します。',
      catalogShot: {
        alt: 'カタログからアプリを自動認識して保護レベルを提案する Sandbox-It のウィザード画面。',
        caption: '自動認識で迷う時間をなくし、安全な開始プリセットを提案します。',
        windowTitle: 'アプリ追加 — カタログ認識',
      },
      inferenceShot: {
        alt: 'Ollama への接続確認が表示されたローカル AI サーバー選択画面。',
        caption: 'このエージェントが会話できるローカル AI サーバーだけを選べます。',
        windowTitle: 'アプリ追加 — ローカル AI サーバー',
      },
    },
    step2: {
      label: 'ステップ 2 / 5',
      title: 'ワンクリックで保護レベルを選択',
      body: '各カテゴリに「厳格」「バランス」「オープン」のプリセットを用意。あとで調整した内容もはっきり表示され、再利用できるカスタムプリセットとして保存できます。',
      bullets: [
        'ブラウザ、AI エージェント、チャット、メディア、CLI など 9 カテゴリ・23 プリセットを搭載。',
        '調整した設定はカテゴリ用・全体用のカスタムプリセットとして保存可能。',
        '概要タブでは現在許可されている内容をいつでもひと目で確認できます。',
      ],
      shot: {
        alt: '保護レベルプリセットとカスタマイズ表示のある Google Chrome の概要タブ。',
        caption: 'Google Chrome の概要：一度選ぶか、好みに調整して保存できます。',
        windowTitle: '概要 — 保護レベル',
      },
    },
    step3: {
      label: 'ステップ 3 / 5',
      title: '7 つの設定タブをのぞいてみよう',
      body: '下のタブをクリックして中身を確認してください。1 つのタブに 1 つの役割だけをまとめているため、設定がごちゃごちゃになりません。',
      appHeaderName: 'Claude Code',
      appHeaderSub: 'ai-agent · Local Coding プリセット',
      protectedBadge: '保護中',
      tablistAria: 'Sandbox-It の設定タブ',
      expertNoteTitle: '標準では初心者向け — 必要なときだけエキスパートモード',
      expertNoteBody:
        '各アプリにあるエキスパートモードは初期状態でオフです。デバイスノードやローカルポート、Unix ソケット、macOS Mach lookup など高度な設定が必要なときだけオンにできます。',
      tabs: [
        {
          id: 'overview',
          label: '概要',
          screenshot: 'tab-overview',
          summary: '許可されている内容のまとめとワンクリックのプリセット切替。',
          points: [
            'フォルダ・サイト・機器の許可状況をひと目で確認。',
            '標準プリセットと自作プリセットをワンクリックで切替。',
            '変更点や注意が必要な箇所がすぐ分かります。',
          ],
          screenshotMeta: {
            alt: 'サマリーカードとプリセットを表示した概要タブ。',
            caption: '概要タブに安全状況とプリセットがすっきりとまとまっています。',
            windowTitle: 'タブ 1 — 概要',
          },
        },
        {
          id: 'files',
          label: 'ファイルとフォルダ',
          screenshot: 'tab-files',
          summary: 'アプリが読み書きできるフォルダを細かく指定できます。',
          points: [
            '作業フォルダやダウンロードなど必要な場所だけを許可。',
            '大切なフォルダは立ち入り禁止にして、うっかり編集を防ぎます。',
            'アプリ自身の設定フォルダは誤って壊さないよう自動保護されます。',
          ],
          screenshotMeta: {
            alt: '許可された書き込み先と拒否パスを表示したファイルとフォルダタブ。',
            caption: 'ホーム全体ではなく必要なフォルダだけにアクセスを絞れます。',
            windowTitle: 'タブ 2 — ファイルとフォルダ',
          },
        },
        {
          id: 'network',
          label: 'ネットワーク',
          screenshot: 'tab-network',
          summary: '接続できるウェブサイト・アドレス・ポートだけを指定します。',
          points: [
            'ドメイン、ワイルドカード、IPv4/IPv6、host:port を個別に許可。',
            'インターネット全面許可は常に明示的な選択のみ。',
            'AI エージェントではここにローカル推論サーバー設定が表示されます。',
          ],
          screenshotMeta: {
            alt: '許可ドメインとローカル AI サーバー設定を表示したネットワークタブ。',
            caption: '本当に必要なサイトとモデルサーバーだけを許可できます。',
            windowTitle: 'タブ 3 — ネットワーク',
          },
        },
        {
          id: 'hardware',
          label: 'ハードウェアと機器',
          screenshot: 'tab-hardware',
          summary: '画面・GPU・マイク・カメラ・クリップボード・端末をオン/オフ。',
          points: [
            'カメラやマイクは通話で必要なときまでブロック可能。',
            '起動に必須の機能はロックされ、クラッシュを防ぎます。',
            'macOS では Apple Events などの Seatbelt 設定もここで調整できます。',
          ],
          screenshotMeta: {
            alt: '画面権限がロックされ音声やカメラのスイッチが並ぶハードウェアタブ。',
            caption: '画面・音声・カメラ・GPU・クリップボードを分かりやすく切替。',
            windowTitle: 'タブ 4 — ハードウェアと機器',
          },
        },
        {
          id: 'credentials',
          label: '認証情報',
          screenshot: 'tab-credentials',
          summary: '秘密鍵やログインファイル、トークンをそっと視界の外へ。',
          points: [
            '~/.ssh や ~/.aws、トークンファイルをアプリごとに拒否またはマスク。',
            '秘密の環境変数を不要なアプリへ渡さないよう保護。',
            'macOS ではファイルマスクが自動で安全な拒否に切り替わります。',
          ],
          screenshotMeta: {
            alt: 'SSH 鍵や AWS 認証情報を隠している認証情報タブ。',
            caption: 'パスワードや SSH 鍵、API トークンを見せないようにできます。',
            windowTitle: 'タブ 5 — 認証情報',
          },
        },
        {
          id: 'activity',
          label: 'アクティビティ',
          screenshot: 'tab-activity',
          summary: 'ブロック・許可された動きをリアルタイムで確認してワンクリック判断。',
          points: [
            '同じ動きは件数付きで 1 行にまとまり、必要に応じて展開可能。',
            'ブロックされたサイトは再起動なしでその場ですぐ許可・拒否。',
            'キーワードや種別、バックエンド失敗で素早く絞り込めます。',
          ],
          screenshotMeta: {
            alt: 'グループ化されたブロック履歴と許可・拒否ボタンを表示したアクティビティタブ。',
            caption: '読みやすい履歴からワンクリックで許可・拒否でき、ブロックしたパスには読み取り／読み書きの付与ができます。',
            windowTitle: 'タブ 6 — アクティビティ',
          },
        },
        {
          id: 'launch',
          label: '起動',
          screenshot: 'tab-launch',
          summary: 'Sandbox-It から起動するか、普段のアプリメニューから起動するか設定。',
          points: [
            '作業フォルダや任意の起動オプションを設定。',
            '補助バックエンドも同じサンドボックス内で同時起動。',
            'ワンクリックでデスクトップメニューに専用ランチャーを追加・削除。',
          ],
          screenshotMeta: {
            alt: '作業フォルダ、Ollama バックエンド、ネイティブランチャーを表示した起動タブ。',
            caption: 'Sandbox-It からも普段のメニューからも安全に起動できます。',
            windowTitle: 'タブ 7 — 起動',
          },
        },
      ],
    },
    step4: {
      label: 'ステップ 4 / 5',
      title: 'アプリの動きを見て、はい・いいえで判断',
      body: '謎のエラーはもうなし。まだ許可リストにないサイトやファイルをアプリが求めると、アクティビティタブにすっきりまとまって表示されます。',
      bullets: [
        'サイトの許可・拒否は実行中のセッションへ即座に反映されます。',
        'ファイル設定は起動時固定のため、フォルダを許可するとワンクリック再起動が出ます。',
        '学習モードとして使い、本当に必要なものだけ開けて他は閉じておけます。',
      ],
      safetyTitle: 'クラッシュ防止機能つき',
      safetyBody:
        '必須機能は自動で保護または警告され、アプリ自身の設定フォルダが誤って拒否された場合は安全に許可して分かりやすくお知らせします。',
      shot: {
        alt: 'ワンクリック操作ボタン付きのアクティビティタブ。',
        caption: '通すかどうかは、シンプルなボタンひとつであなたが決めます。',
        windowTitle: 'アクティビティ — ライブ確認',
      },
    },
    step5: {
      label: 'ステップ 5 / 5',
      title: 'Sandbox-It からも、いつものメニューからも起動',
      body: '設定が終われば毎回 Sandbox-It を開く必要はありません。ネイティブランチャーを入れると、Linux や macOS の通常メニューから保護付きで起動できます。',
      bullets: [
        'Linux/WSL2 では .desktop、macOS では ~/Applications に .app ラッパーを作成。',
        '二重起動ガード：未保護のコピーが起動中なら先に終了するか確認します。',
        '宣言したバックエンドも同じ隔離環境で起動し、システムトレイからすぐ確認できます。',
      ],
      shot: {
        alt: 'バックエンドとネイティブランチャーが表示された起動タブ。',
        caption: 'いつものアイコン・いつものメニューのまま、静かに保護されます。',
        windowTitle: '起動 — ランチャーとバックエンド',
      },
    },
    nextTitle: '安全性の仕組みも見てみますか？',
    nextBody:
      '何を守れるのか、現時点での制限、対応 OS を分かりやすくまとめています。',
    nextCta: '安全性と機能を見る',
    skipToDownload: 'ダウンロードへ直接進む',
  },
  features: {
    eyebrow: '安全性と機能',
    title: '確かな保護。正直な限界。',
    subtitle:
      'Sandbox-It は OS 標準のサンドボックス機能を使用します。うるさいポップアップは出さず、できることとできないことを率直に伝えます。',
    protectsTitle: '毎日のちょっとした安心',
    protectsSubtitle:
      'アプリに必要なものだけを見せれば、よくある 4 つの気がかりはすっと消えます。',
    pillars: [
      {
        title: '秘密鍵は秘密のまま',
        body: 'SSH 鍵やクラウド認証情報、トークンファイルをアプリごとにすっきり非表示・マスク。',
        example: '例：コード支援ツールに ~/.ssh や ~/.aws を一切見せずに作業できます。',
      },
      {
        title: '勝手な外向け通信なし',
        body: '外向きの通信はドメインとポートで分かりやすく許可。全面許可はいつでも自分の選択です。',
        example: '例：不要なテレメトリを止めつつ、必要なサイトだけ利用できます。',
      },
      {
        title: '関係ないファイルは触らせない',
        body: '張り切りすぎた AI やおかしなパッケージが別ファイルに触ろうとしたら、OS がやさしく「お断り」します。',
        example: '例：1 つのプロジェクトフォルダだけ書き込みを許可して他を守れます。',
      },
      {
        title: 'カメラとマイクは呼んだときだけ',
        body: 'カメラ・マイク・画面・GPU・クリップボード・端末をシンプルなオン/オフで切替。',
        example: '例：ブラウザはウェブ閲覧のみ許可し、カメラとマイクはオフのまま。',
      },
    ],
    honestyTitle: '早期開発段階 — 透明性を重視',
    honestyBody:
      'Sandbox-It は 1.0 未満の実験的ソフトウェアです。@bramvanoploo/sandbox-runtime（Linux/WSL2 は bubblewrap + seccomp、macOS は Seatbelt）で動作し、現時点ではベストエフォートです。',
    honestyLimits: [
      'OS のカーネル自体が侵害された場合は防げません。',
      '専用のパスワードマネージャーの代わりにはなりません。',
      'Sandbox-It 自身のウィンドウはサンドボックス化されません。',
      'ルールは子プロセス単位ではなくアプリ単位で適用されます。',
    ],
    builtInTitle: '他にも充実した標準機能',
    builtInSubtitle: '日々の手間を減らすスマートな自動化。',
    highlights: [
      {
        title: '約 21,500 件のアプリカタログ',
        body: '人気の Linux / macOS アプリをすぐ認識し、適切なカテゴリと初期設定を適用。',
      },
      {
        title: 'ローカル AI サーバー保護',
        body: 'Ollama、LM Studio、llama.cpp、vLLM などを確認し、選んだ接続先だけ許可。',
      },
      {
        title: 'クラッシュ防止と固有フォルダ保護',
        body: '必須機能を守り、アプリ自身の設定フォルダを維持して、不整合も警告します。',
      },
      {
        title: 'ネイティブランチャー & バックエンド',
        body: '通常のメニューから保護起動し、補助サービスも同じサンドボックスで実行。',
      },
      {
        title: 'システムトレイ & 自動起動',
        body: '実行中のセッションをトレイで一覧表示し、誤終了も防止します。',
      },
      {
        title: '診断機能 & 署名付き更新',
        body: '不足している依存関係を丁寧に説明し、AppImage と macOS .app で安全に自動更新。',
      },
    ],
    diagnosticsShot: {
      alt: 'Linux 環境や bubblewrap、socat、画面・音声の状態を表示するシステムと診断画面。',
      caption: '不足している環境要件があれば「システムと診断」で分かりやすく確認できます。',
      windowTitle: 'システムと診断 — ヘルスチェック',
    },
    platformsTitle: '対応プラットフォーム',
    platformsSubtitle: 'Linux・WSL2・macOS で一貫したシンプルな操作感。',
    tableHeaders: {
      platform: 'プラットフォーム',
      engine: 'サンドボックスエンジン',
      launchers: 'ネイティブランチャー',
      notes: '備考',
    },
    platforms: [
      {
        name: 'Linux (X11 / Wayland、全 WM・DE)',
        engine: 'bubblewrap + seccomp',
        launchers: '~/.local/share/applications 内の .desktop',
        notes: 'bwrap と socat が必要。XDG 自動起動に対応。',
      },
      {
        name: 'WSL2 / WSLg',
        engine: 'bubblewrap + seccomp',
        launchers: '.desktop エントリ',
        notes: '/mnt/wslg と /dev/dxg に対応。ミラーリング無効時は Windows ホスト IP が必要。',
      },
      {
        name: 'macOS (Apple Silicon & Intel)',
        engine: 'Seatbelt (sandbox-exec)',
        launchers: '~/Applications 内のラッパー .app',
        notes: 'ユニバーサルバイナリ。LaunchAgent、TCC・Gatekeeper が適用。',
      },
    ],
    noWindowsNote: 'ネイティブ Windows は現在未対応です（Windows では WSL2 / WSLg をご利用ください）。',
    nextTitle: 'Sandbox-It を試してみますか？',
    nextBody: 'お使いのシステム向けの最新版を入手し、約 1 分で最初のアプリをサンドボックス化できます。',
    nextCta: 'ダウンロードへ進む',
  },
  download: {
    eyebrow: 'ダウンロード',
    title: 'Sandbox-It v{version} を入手',
    subtitle:
      '無料・オープンソース（GPL-2.0）。GitHub Releases から直接ダウンロードできます。',
    releaseBadge: '最新リリース: v{version}',
    licenseBadge: 'GPL-2.0 オープンソース',
    releaseNotesLink: 'リリースノートを見る',
    tablistAria: 'OS を選択',
    tabs: {
      linux: 'Linux',
      macos: 'macOS',
      wsl2: 'WSL2 / WSLg',
    },
    recommendedBadge: 'おすすめ',
    autoUpdatesNote: '署名付き自動アップデート対応',
    linux: {
      appImageTitle: 'AppImage (x86_64)',
      appImageBody:
        'インストール不要でほとんどの Linux ディストリビューションで動作。アプリ内自動更新を使うなら最適です。',
      appImageButton: 'AppImage をダウンロード',
      appImageMeta: 'x86_64 のみ · 署名付き自動更新',
      debTitle: 'Debian / Ubuntu (.deb)',
      debBody: 'Ubuntu、Debian、Linux Mint、Pop!_OS などのネイティブパッケージ。',
      rpmTitle: 'Fedora / RHEL (.rpm)',
      rpmBody: 'Fedora、openSUSE など RPM 系ディストリビューション向けパッケージ。',
      x64Label: 'x86_64 をダウンロード',
      arm64Label: 'ARM64 をダウンロード',
      depsTitle: 'Linux の必須パッケージ',
      depsBody:
        'bubblewrap (bwrap) と socat をインストールしてください。不足している場合は「システムと診断」がお知らせします。',
    },
    macos: {
      dmgTitle: 'ユニバーサルインストーラー (.dmg)',
      dmgBody:
        'Apple Silicon（M シリーズ）と Intel Mac の両方に 1 つで対応。Applications へドラッグして開くだけです。',
      dmgButton: 'ユニバーサル .dmg をダウンロード',
      dmgMeta: 'Apple Silicon & Intel · 署名付き自動更新',
      noteTitle: 'macOS についての注意',
      noteBody:
        'macOS 標準の Seatbelt (sandbox-exec) を使用し、~/Applications にラッパー .app を作成します。TCC や Gatekeeper が適用されます。',
    },
    wsl2: {
      title: 'WSL2 / WSLg で使う',
      body: 'WSL2 内に Linux 版 .deb または x86_64 AppImage をインストールしてください。/mnt/wslg と /dev/dxg に対応しています。',
      debX64Button: '.deb (x86_64)',
      debArm64Button: '.deb (ARM64)',
      appImageButton: 'AppImage (x86_64)',
      noteTitle: 'Windows 側のローカル AI サーバーへの接続',
      noteBody:
        'Ollama や LM Studio が Windows 側で動いている場合、ミラーネットワークが無効なら Windows ホストの IP を許可してください。',
    },
    allAssetsLink: 'GitHub ですべてのファイルと署名を見る',
    firstMinuteTitle: '最初の 60 秒',
    firstMinuteSteps: [
      {
        number: '1',
        title: 'インストールして起動',
        body: 'Sandbox-It を開き、必要なら「システムと診断」で準備状況を確認します。',
      },
      {
        number: '2',
        title: '「追加」からアプリを選択',
        body: 'カタログが定番アプリを自動認識し、バランスの良い設定を提案します。',
      },
      {
        number: '3',
        title: '起動するかメニューへ追加',
        body: '起動してライブ履歴を見るか、いつものメニューから開けるランチャーを追加します。',
      },
    ],
    linksTitle: '関連リンク',
    links: {
      github: 'GitHub のソースコード',
      usage: '使い方ガイド',
      architecture: '内部の仕組み',
      runtime: 'sandbox-runtime エンジン',
    },
  },
};
