import type { Messages } from '../types';

export const fi: Messages = {
  meta: {
    description:
      'Sandbox-It antaa sinulle helpon yhden napsautuksen hallinnan siihen, mitä sovellukset ja tekoälyagentit saavat käyttää Linuxissa, WSL2:ssa ja macOS:ssä.',
    titles: {
      home: 'Sandbox-It — Helppo hiekkalaatikko sovelluksille ja tekoälyagenteille',
      walkthrough: 'Opas — Sandbox-It',
      features: 'Turvallisuus ja ominaisuudet — Sandbox-It',
      download: 'Lataa — Sandbox-It',
    },
  },
  common: {
    skipToContent: 'Siirry pääsisältöön',
    brandLabel: 'Sandbox-It etusivu',
    zoomHint: 'Suurenna napsauttamalla',
    closeLightbox: 'Sulje suurennettu kuva',
    openMenu: 'Avaa valikko',
    closeMenu: 'Sulje valikko',
    switchToLight: 'Vaihda vaaleaan teemaan',
    switchToDark: 'Vaihda tummaan teemaan',
    languageLabel: 'Kieli',
    nextStepLabel: 'Seuraava vaihe',
    backToTop: 'Takaisin ylös',
    badgeVersion: 'v{version}',
  },
  splash: {
    ariaLabel: 'Ladataan Sandbox-It',
    caption: 'Ladataan Sandbox-It…',
    skipHint: 'Ohita napsauttamalla mitä tahansa kohtaa',
  },
  earlyDev: {
    badge: 'Varhainen & aktiivinen kehitys',
    splashLabel: 'Varhainen & aktiivinen kehitys — odota bugeja ja puuttuvia ominaisuuksia',
    bannerText:
      'Sandbox-It on varhaisessa, aktiivisessa kehitysvaiheessa. Se sisältää varmasti bugeja, keskeneräisyyksiä ja puuttuvaa toiminnallisuutta — käytä harkiten.',
  },
  nav: {
    primaryAria: 'Päänavigaatio',
    home: 'Etusivu',
    walkthrough: 'Opas',
    features: 'Ominaisuudet',
    download: 'Lataa',
    downloadCta: 'Lataa',
  },
  footer: {
    tagline:
      'Rauhallinen yhden napsautuksen eristys Linuxille, WSL2:lle ja macOS:lle. Tehty pitämään tiedostot, tilit ja yksityisyys omissa käsissäsi.',
    replayIntro: 'Toista aloitus uudelleen',
    github: 'GitHub',
    docs: 'Dokumentaatio',
    engine: 'sandbox-runtime',
    license: 'GPL-2.0-lisenssi',
  },
  home: {
    badge: 'v{version} · Linux, WSL2 & macOS',
    title: 'Päätä itse, mihin sovelluksesi — ja tekoälyagentit — yltävät.',
    subtitle:
      'Sovellukset voivat olla hieman uteliaita, ja tekoälyapurit tykkäävät vaeltaa ympäriinsä. Sandbox-It antaa jokaiselle siistin työtilan, jossa on vain ne kansiot, sivustot ja laitteet, joihin sanot kyllä.',
    primaryCta: 'Katso opas',
    secondaryCta: 'Lataa v{version}',
    heroScreenshot: {
      alt: 'Sandbox-It pääikkuna, jossa Claude Code toimii suojatussa hiekkalaatikossa.',
      caption: 'Claude Code pyörii turvallisesti Sandbox-Itissä — ilman muistettavia komentoja.',
      windowTitle: 'Sandbox-It — Suojattu istunto',
    },
    problemEyebrow: 'Miksi hiekkalaatikko?',
    problemTitle: 'Sovelluksesi eivät tarvitse avaimia koko taloon.',
    problemSubtitle:
      'Keskusteluohjelma tai koodiapuri tarvitsee vain muutaman kansion ja sivuston — ei koko tietokonettasi.',
    problems: [
      {
        number: '01',
        title: 'Tavalliset sovellukset ovat hieman liian uteliaita',
        body: 'Oletuksena useimmat ohjelmat voivat kurkistaa tiedostoihisi, selaimen profiileihin ja tallennettuihin kirjautumisiin — vaikkei niillä olisi siihen mitään syytä.',
      },
      {
        number: '02',
        title: 'Tekoälyapurit ovat innokkaita — joskus turhankin',
        body: 'Koodausagentit lukevat tiedostoja, ajavat komentoja ja improvisoivat. Selkeä työtila pitää SSH-avaimet, pilvitunnukset ja omat kansiot turvallisesti sivussa.',
      },
      {
        number: '03',
        title: 'Järjestelmän hiekkalaatikko vaatii yleensä ohjekirjan',
        body: 'Käyttöjärjestelmässäsi on jo hyvät sisäänrakennetut suojamuurit (bubblewrap, seccomp, Seatbelt), mutta niiden käsin säätäminen ei ole kenenkään unelma-iltapäivä.',
      },
    ],
    promiseEyebrow: 'Miten Sandbox-It auttaa',
    promiseTitle: 'Jämäkkä suoja kolmessa helpossa vaiheessa.',
    promiseSubtitle:
      'Sandbox-It hoitaa hankalat asetukset taustalla, joten kuka tahansa voi laittaa sovelluksen hiekkalaatikkoon alle minuutissa.',
    steps: [
      {
        number: '1',
        title: 'Valitse sovellus',
        body: 'Valitse asennettu sovellus tai kirjoita komento. Sandbox-It tunnistaa noin 21 500 sovellusta automaattisesti.',
      },
      {
        number: '2',
        title: 'Valitse suojaustaso',
        body: 'Valitse Tiukka, Tasapainoinen tai Avoin yhdellä napsautuksella. Jokainen esiasetus pitää sovelluksen toimivana ja piilottaa turhan.',
      },
      {
        number: '3',
        title: 'Pidä hallinta käsissäsi',
        body: 'Käynnistä normaalisti ja seuraa estettyjä yrityksiä reaaliajassa. Salli tai estä yhdellä napsautuksella — ilman päätettä.',
      },
    ],
    nextTitle: 'Haluatko nähdä jokaisen näkymän läheltä?',
    nextBody:
      'Seuraa 5-vaiheista opasta ja katso, kuinka helppoa sovelluksen lisääminen, tason valinta ja toiminnan seuranta on.',
    nextCta: 'Aloita opas',
  },
  walkthrough: {
    eyebrow: 'Ohjattu opas',
    title: 'Suojaa mikä tahansa sovellus vaihe vaiheelta.',
    subtitle:
      'Yksi asia kerrallaan. Ilman vaikeaa ammattikieltä. Kaikki alla olevat kuvat ovat aitoja Sandbox-It-kuvakaappauksia.',
    progressAria: 'Oppaan vaiheet',
    progressItems: [
      { href: '#step-add', label: '1. Lisää' },
      { href: '#step-preset', label: '2. Taso' },
      { href: '#step-tabs', label: '3. 7 välilehteä' },
      { href: '#step-activity', label: '4. Tapahtumat' },
      { href: '#step-launch', label: '5. Käynnistä' },
    ],
    step1: {
      label: 'Vaihe 1 / 5',
      title: 'Lisää mikä tahansa sovellus sekunneissa',
      body: 'Napsauta Lisää, valitse sovellus tai komento, ja Sandbox-It täyttää järkevät oletusarvot puolestasi. Luettelo tuntee noin 21 500 Linux- ja macOS-sovellusta — ja arvaa luokan uusille skripteille.',
      switcherAria: 'Valitse esimerkki',
      catalogTab: 'Mikä tahansa (Luettelo)',
      inferenceTab: 'Tekoälyagentit & paikalliset mallit',
      catalogNote:
        'Tunnistetut sovellukset siirtyvät suoraan suojaustason valintaan ilman käsin tehtäviä sääntöjä.',
      inferenceNote:
        'Tekoälyagenteille Sandbox-It tarkistaa paikalliset mallipalvelimet (Ollama, LM Studio, llama.cpp, vLLM ym.) ja sallii vain valitsemasi.',
      catalogShot: {
        alt: 'Sandbox-Itin lisäystoiminto tunnistaa sovelluksen luettelosta ja ehdottaa suojaustasoja.',
        caption: 'Automaattinen tunnistus poistaa arvailun ja suosittelee turvallista aloitustasoa.',
        windowTitle: 'Lisää sovellus — Luettelo',
      },
      inferenceShot: {
        alt: 'Paikallisten tekoälypalvelinten valinta, jossa Ollama on tavoitettavissa.',
        caption: 'Salli vain ne paikalliset tekoälypalvelimet, joihin agentti saa olla yhteydessä.',
        windowTitle: 'Lisää sovellus — Tekoälypalvelimet',
      },
    },
    step2: {
      label: 'Vaihe 2 / 5',
      title: 'Valitse suojaustaso yhdellä napsautuksella',
      body: 'Jokaisessa luokassa on valmiit tasot: Tiukka, Tasapainoinen tai Avoin. Jos muutat asetuksia myöhemmin, Sandbox-It näyttää täsmälleen mitä muutit — ja voit tallentaa oman esiasetuksen.',
      bullets: [
        '9 luokkaa ja 23 valmista esiasetusta selaimille, tekoälyagenteille, viestintään, mediaan ja komentoriville.',
        'Tallenna mikä tahansa muokattu kokoonpano uudelleenkäytettäväksi omaksi tasoksi.',
        'Yhteenveto näyttää aina selkeästi, mikä on nyt sallittua.',
      ],
      shot: {
        alt: 'Google Chromen Yhteenveto-välilehti suojaustasoineen ja muokattu-merkintöineen.',
        caption: 'Google Chrome Yhteenveto: valitse taso kerran tai muokkaa ja tallenna omasi.',
        windowTitle: 'Yhteenveto — Suojaustasot',
      },
    },
    step3: {
      label: 'Vaihe 3 / 5',
      title: 'Tutustu kaikkiin 7 välilehteen',
      body: 'Napsauta välilehteä nähdäksesi, mitä se säätää. Jokainen välilehti hoitaa yhden selkeän osan eristyksestä ilman yhtä valtavaa asetusseinää.',
      appHeaderName: 'Claude Code',
      appHeaderSub: 'ai-agent · Local Coding -taso',
      protectedBadge: 'Suojattu',
      tablistAria: 'Sandbox-Itin asetusvälilehdet',
      expertNoteTitle: 'Helppo oletuksena — Asiantuntijatila tarvittaessa',
      expertNoteBody:
        'Jokaisessa sovelluksessa on oletuksena pois päältä oleva Asiantuntijatila. Kytke se päälle vain edistyneisiin säätöihin, kuten laitesolmuihin, paikallisiin portteihin, Unix-pistokkeisiin tai macOS Mach lookupiin.',
      tabs: [
        {
          id: 'overview',
          label: 'Yhteenveto',
          screenshot: 'tab-overview',
          summary: 'Selkeä näkymä sovelluksen oikeuksiin ja yhden napsautuksen esiasetuksiin.',
          points: [
            'Näe sallitut kansiot, sivustot ja laitteet yhdellä silmäyksellä.',
            'Vaihda valmiiden ja omien esiasetusten välillä kerralla.',
            'Huomaa heti, jos tasoa on muokattu tai se vaatii huomiota.',
          ],
          screenshotMeta: {
            alt: 'Yhteenveto-välilehti kortteineen ja suojaustasoineen.',
            caption: 'Yhteenveto kokoaa oikeudet ja tasot yhteen rauhalliseen paikkaan.',
            windowTitle: 'Välilehti 1 — Yhteenveto',
          },
        },
        {
          id: 'files',
          label: 'Tiedostot ja kansiot',
          screenshot: 'tab-files',
          summary: 'Päätä, mitä kansioita sovellus saa lukea tai muokata.',
          points: [
            'Anna pääsy vain tarvittaviin kansioihin, kuten projektiin tai Latauksiin.',
            'Pidä arkaluontoiset kansiot pois päältä, ettei vahinkoja pääse sattumaan.',
            'Sovelluksen oma asetuskansio pysyy suojattuna automaattisesti.',
          ],
          screenshotMeta: {
            alt: 'Tiedostot ja kansiot -välilehti sallittuina ja estettyinä polkuina.',
            caption: 'Rajoita pääsy tiettyihin kansioihin koko kotikansion sijaan.',
            windowTitle: 'Välilehti 2 — Tiedostot ja kansiot',
          },
        },
        {
          id: 'network',
          label: 'Verkko',
          screenshot: 'tab-network',
          summary: 'Valitse täsmälleen, mihin sivustoihin, osoitteisiin ja portteihin sovellus saa yhdistää.',
          points: [
            'Salli verkkotunnuksia, jokerimerkkejä, IPv4/IPv6-sääntöjä tai tarkkoja host:port-pareja.',
            'Avoin internet on aina tietoinen valinta — ei piilotettua jokerimerkkiä.',
            'Tekoälyagenteilla paikalliset mallipalvelimet löytyvät suoraan täältä.',
          ],
          screenshotMeta: {
            alt: 'Verkko-välilehti sallittuina verkkotunnuksina ja paikallisina tekoälypalvelimina.',
            caption: 'Salli vain sivustot ja palvelimet, joita sovellus todella tarvitsee.',
            windowTitle: 'Välilehti 3 — Verkko',
          },
        },
        {
          id: 'hardware',
          label: 'Laitteisto ja laitteet',
          screenshot: 'tab-hardware',
          summary: 'Kytke näyttö, GPU, mikrofoni, kamera, leikepöytä ja pääte päälle tai pois.',
          points: [
            'Pidä kamera ja mikrofoni estettyinä, kunnes tarvitset niitä puheluun.',
            'Sovelluksen käynnistymiselle välttämättömät oikeudet lukitaan kaatumisten estämiseksi.',
            'macOS:ssä Seatbelt-valinnat, kuten Apple Events, näkyvät täällä.',
          ],
          screenshotMeta: {
            alt: 'Laitteisto-välilehti lukitulla näyttövalinnalla ja kytkimillä.',
            caption: 'Selkeät kytkimet näytölle, äänelle, kameralle, GPU:lle ja leikepöydälle.',
            windowTitle: 'Välilehti 4 — Laitteisto ja laitteet',
          },
        },
        {
          id: 'credentials',
          label: 'Tunnukset',
          screenshot: 'tab-credentials',
          summary: 'Pidä salaiset avaimet, kirjautumistiedostot ja tokenit siististi poissa näkyvistä.',
          points: [
            'Estä tai peitä ~/.ssh, ~/.aws ja tokentiedostot sovelluskohtaisesti.',
            'Pidä salaiset ympäristömuuttujat poissa turhista ohjelmista.',
            'macOS:ssä tiedostojen peittäminen muuttuu automaattisesti turvalliseksi estoksi.',
          ],
          screenshotMeta: {
            alt: 'Tunnukset-välilehti piilottamassa SSH- ja AWS-avaimia.',
            caption: 'Pidä salasanat, SSH-avaimet ja API-tokenit näkymättömissä.',
            windowTitle: 'Välilehti 5 — Tunnukset',
          },
        },
        {
          id: 'activity',
          label: 'Tapahtumat',
          screenshot: 'tab-activity',
          summary: 'Seuraa estettyjä ja sallittuja yrityksiä reaaliajassa ja päätä yhdellä napsautuksella.',
          points: [
            'Toistuvat tapahtumat niputetaan siististi avattavan laskurin alle.',
            'Salli tai estä verkkosivusto heti käynnistämättä sovellusta uudelleen.',
            'Suodata hakusanalla, tyypillä tai epäonnistuneilla taustapalveluilla.',
          ],
          screenshotMeta: {
            alt: 'Tapahtumat-välilehti niputettuine estoineen ja Salli/Estä-painikkeineen.',
            caption: 'Selkeä loki, jossa Salli ja Estä ovat yhden napsautuksen päässä sekä lukemis-/kirjoitusoikeudet estetyille poluille.',
            windowTitle: 'Välilehti 6 — Tapahtumat',
          },
        },
        {
          id: 'launch',
          label: 'Käynnistys',
          screenshot: 'tab-launch',
          summary: 'Hallitse sovelluksen käynnistymistä Sandbox-Itistä tai normaalista valikosta.',
          points: [
            'Aseta työkansio ja valinnaiset käynnistysparametrit.',
            'Määritä taustapalvelut toimimaan samassa hiekkalaatikossa.',
            'Asenna tai poista oma pikakuvake sovellusvalikosta yhdellä painikkeella.',
          ],
          screenshotMeta: {
            alt: 'Käynnistys-välilehti työkansioineen, Ollama-palveluineen ja pikakuvakkeineen.',
            caption: 'Käynnistä Sandbox-Itistä tai lisää suojattu kuvake tavalliseen valikkoon.',
            windowTitle: 'Välilehti 7 — Käynnistys',
          },
        },
      ],
    },
    step4: {
      label: 'Vaihe 4 / 5',
      title: 'Näe mitä sovellus yrittää — ja vastaa kyllä tai ei',
      body: 'Ei arvoituksellisia virheitä. Kun sovellus pyytää sivustoa tai tiedostoa, joka ei vielä ole listalla, se näkyy selkeästi niputettuna Tapahtumat-välilehdellä.',
      bullets: [
        'Salli tai Estä päivittää sivustosäännöt välittömästi käynnissä olevaan istuntoon.',
        'Tiedostosäännöt asetetaan käynnistyksessä, joten kansion salliminen tarjoaa Käynnistä uudelleen -napin.',
        'Käytä oppimistilana: katso mitä sovellus oikeasti pyytää ja sulje muu kiinni.',
      ],
      safetyTitle: 'Sisäänrakennettu kaatumissuoja',
      safetyBody:
        'Sandbox-It estää yleiset virheet: välttämättömät oikeudet suojataan ja jos sääntö estää sovelluksen oman kansion, se sallitaan turvallisesti selkeällä ilmoituksella.',
      shot: {
        alt: 'Tapahtumat-välilehti niputettuine estoineen ja toimintopainikkeineen.',
        caption: 'Sinä päätät, mikä pääsee läpi — yksi helppo painike kerrallaan.',
        windowTitle: 'Tapahtumat — Reaaliaikainen tarkistus',
      },
    },
    step5: {
      label: 'Vaihe 5 / 5',
      title: 'Käynnistä Sandbox-Itistä — tai tavallisesta valikosta',
      body: 'Kun sovellus on valmis, Sandbox-Itiä ei tarvitse edes avata joka kerta. Asenna pikakuvake ja käynnistä sovellus suojattuna Linuxin tai macOS:n valikosta.',
      bullets: [
        'Luo tavallisen .desktop-tiedoston Linuxissa/WSL2:ssa ja .app-paketin ~/Applications-kansioon macOS:ssä.',
        'Yhden instanssin suoja: jos sovellus pyörii jo suojaamattomana, Sandbox-It pyytää pysäyttämään sen ensin.',
        'Taustapalvelut käynnistyvät samaan hiekkalaatikkoon ja ilmoitusalue pitää istunnot lähellä.',
      ],
      shot: {
        alt: 'Käynnistys-välilehti taustapalveluineen ja asennettuine pikakuvakkeineen.',
        caption: 'Sama kuvake, sama valikko — vain hiljaa suojattuna joka kerta.',
        windowTitle: 'Käynnistys — Pikakuvakkeet ja taustapalvelut',
      },
    },
    nextTitle: 'Haluatko nähdä, miten turvallisuus toimii?',
    nextBody:
      'Katso miltä Sandbox-It suojaa, mitkä ovat sen rehelliset rajat ja mitä alustoja tuetaan.',
    nextCta: 'Tutustu turvallisuuteen',
    skipToDownload: 'Tai siirry suoraan lataukseen',
  },
  features: {
    eyebrow: 'Turvallisuus ja ominaisuudet',
    title: 'Selkeä suoja. Rehelliset rajat.',
    subtitle:
      'Sandbox-It käyttää käyttöjärjestelmän sisäänrakennettuja hiekkalaatikkosääntöjä — ilman ärsyttäviä ponnahdusikkunoita — ja kertoo rehellisesti, mitä se voi ja ei voi tehdä.',
    protectsTitle: 'Mielenrauhaa arkeen',
    protectsSubtitle:
      'Neljä tavallista huolta, jotka katoavat kun jokainen sovellus näkee vain tarvitsemansa.',
    pillars: [
      {
        title: 'Yksityiset avaimet pysyvät yksityisinä',
        body: 'Pidä SSH-avaimet, pilvitunnukset ja tokenit siististi piilossa tai peitettyinä sovelluskohtaisesti.',
        example: 'Esimerkki: koodausapuri muokkaa projektiasi näkemättä ~/.ssh- tai ~/.aws-kansioita.',
      },
      {
        title: 'Ei yllätyksellisiä puheluita kotiin',
        body: 'Lähtevä verkkoliikenne käyttää selkeitä listoja. Avoin internet on aina sinun valintasi.',
        example: 'Esimerkki: estä tuntemattomat telemetriapalvelimet ja pidä tarvitsemasi sivusto toiminnassa.',
      },
      {
        title: 'Ei harhailevia tiedostomuutoksia',
        body: 'Jos liian innokas tekoälyagentti tai paketti yrittää muokata muita tiedostoja, järjestelmä sanoo kohteliaasti ei.',
        example: 'Esimerkki: salli kirjoitus vain yhteen projektikansioon ja suojaa muu kotikansio.',
      },
      {
        title: 'Kamera & mikrofoni vain kutsusta',
        body: 'Kamera, mikrofoni, näyttö, GPU, leikepöytä ja pääte ovat helppoja päälle/pois-valintoja.',
        example: 'Esimerkki: käytä selainta verkossa kamera ja mikrofoni suljettuina.',
      },
    ],
    honestyTitle: 'Varhainen kehitysvaihe — avoin luonnostaan',
    honestyBody:
      'Sandbox-It on kokeellinen pre-1.0-ohjelmisto. Suojaus perustuu @bramvanoploo/sandbox-runtime-moottoriin (bubblewrap + seccomp Linuxissa/WSL2:ssa, Seatbelt macOS:ssä) ja on tällä hetkellä parhaan kyvyn mukainen suoja.',
    honestyLimits: [
      'Ei suojaa murretulta käyttöjärjestelmän ytimeltä.',
      'Ei korvaa varsinaista salasana- tai salaisuuksienhallintaa.',
      'Ei eristä itse Sandbox-Itin käyttöliittymäikkunaa.',
      'Säännöt koskevat sovellusta kokonaisuutena, eivät jokaista aliprosessia erikseen.',
    ],
    builtInTitle: 'Kaikki muu valmiina mukana',
    builtInSubtitle: 'Älykästä automaatiota, joka vähentää käsin tehtävää ylläpitoa.',
    highlights: [
      {
        title: '~21 500 sovelluksen luettelo',
        body: 'Suosittujen Linux- ja macOS-sovellusten välitön tunnistus ja sopiva aloitustaso.',
      },
      {
        title: 'Paikallisten tekoälypalvelinten suoja',
        body: 'Tarkista Ollama, LM Studio, llama.cpp, vLLM ym. — salli vain valitsemasi osoitteet.',
      },
      {
        title: 'Kaatumissuoja ja omat kansiot',
        body: 'Tärkeät oikeudet suojataan, omat asetuskansiot pysyvät käytössä ja ongelmat näytetään.',
      },
      {
        title: 'Pikakuvakkeet ja taustapalvelut',
        body: 'Käynnistä suojattuna normaalista valikosta ja aja apupalvelut samassa hiekkalaatikossa.',
      },
      {
        title: 'Ilmoitusalue ja automaattinen käynnistys',
        body: 'Pidä käynnissä olevat istunnot näkyvissä (valinnaiset kuvakkeet) ilman vahinkosulkemisia.',
      },
      {
        title: 'Diagnostiikka ja allekirjoitetut päivitykset',
        body: 'Sisäänrakennettu tarkistus kertoo puuttuvat osat ja AppImage/macOS päivittyvät turvallisesti.',
      },
    ],
    diagnosticsShot: {
      alt: 'Järjestelmä ja diagnostiikka -näkymä Linuxin, bubblewrapin, socatin, näytön ja äänen tilalla.',
      caption: 'Järjestelmä ja diagnostiikka tarkistaa koneesi ja selittää selkeästi, jos jotain puuttuu.',
      windowTitle: 'Järjestelmä ja diagnostiikka — Tarkistus',
    },
    platformsTitle: 'Tuetut alustat',
    platformsSubtitle: 'Yksi selkeä käyttöliittymä Linuxille, WSL2:lle ja macOS:lle.',
    tableHeaders: {
      platform: 'Alusta',
      engine: 'Hiekkalaatikkumoottori',
      launchers: 'Pikakuvakkeet',
      notes: 'Huomioita',
    },
    platforms: [
      {
        name: 'Linux (X11 / Wayland, kaikki WM:t ja DE:t)',
        engine: 'bubblewrap + seccomp',
        launchers: '.desktop kansiossa ~/.local/share/applications',
        notes: 'Vaatii bwrapin ja socatin; XDG-autostart tuettu.',
      },
      {
        name: 'WSL2 / WSLg',
        engine: 'bubblewrap + seccomp',
        launchers: '.desktop-tiedostot',
        notes: 'Tukee /mnt/wslg ja /dev/dxg; Windowsin IP tarvitaan isäntäkoneen AI-palvelimille ilman peiliverkkoa.',
      },
      {
        name: 'macOS (Apple Silicon & Intel)',
        engine: 'Seatbelt (sandbox-exec)',
        launchers: 'Wrapper-.app kansiossa ~/Applications',
        notes: 'Yleiskäännös; LaunchAgent; TCC ja Gatekeeper pätevät.',
      },
    ],
    noWindowsNote: 'Natiivia Windowsia ei vielä tueta (käytä Windowsissa WSL2 / WSLg).',
    nextTitle: 'Valmis kokeilemaan Sandbox-Itiä?',
    nextBody: 'Lataa uusin versio järjestelmällesi ja eristä ensimmäinen sovelluksesi noin minuutissa.',
    nextCta: 'Siirry lataukseen',
  },
  download: {
    eyebrow: 'Lataa',
    title: 'Hanki Sandbox-It v{version}',
    subtitle:
      'Ilmainen, avointa lähdekoodia (GPL-2.0) ja saatavilla suoraan GitHub Releasesista. Valitse järjestelmäsi alta.',
    releaseBadge: 'Uusin versio: v{version}',
    licenseBadge: 'GPL-2.0 Avoin lähdekoodi',
    releaseNotesLink: 'Lue julkaisutiedot',
    tablistAria: 'Valitse käyttöjärjestelmä',
    tabs: {
      linux: 'Linux',
      macos: 'macOS',
      wsl2: 'WSL2 / WSLg',
    },
    recommendedBadge: 'Suositeltu',
    autoUpdatesNote: 'Tukee allekirjoitettuja automaattisia päivityksiä',
    linux: {
      appImageTitle: 'AppImage (x86_64)',
      appImageBody:
        'Toimii lähes kaikissa Linux-jakeluissa ilman asennusta. Paras valinta automaattisiin päivityksiin.',
      appImageButton: 'Lataa AppImage',
      appImageMeta: 'Vain x86_64 · Allekirjoitetut päivitykset',
      debTitle: 'Debian / Ubuntu (.deb)',
      debBody: 'Natiivipaketti Ubuntulle, Debianille, Linux Mintille, Pop!_OS:lle ja vastaaville.',
      rpmTitle: 'Fedora / RHEL (.rpm)',
      rpmBody: 'Natiivipaketti Fedoralle, openSUSElle ja RPM-pohjaisille jakeluille.',
      x64Label: 'Lataa x86_64',
      arm64Label: 'Lataa ARM64',
      depsTitle: 'Linuxin vaatimukset',
      depsBody:
        'Varmista, että bubblewrap (bwrap) ja socat on asennettu. Jos jokin puuttuu, Järjestelmä ja diagnostiikka kertoo sen heti.',
    },
    macos: {
      dmgTitle: 'Yleisasennuspaketti (.dmg)',
      dmgBody:
        'Yksi lataus sekä Apple Silicon (M-sarja) että Intel-Maceille. Vedä Sandbox-It Ohjelmat-kansioon ja avaa se.',
      dmgButton: 'Lataa yleis-.dmg',
      dmgMeta: 'Apple Silicon & Intel · Allekirjoitetut päivitykset',
      noteTitle: 'macOS-huomio',
      noteBody:
        'Käyttää Applen sisäänrakennettua Seatbelt-moottoria (sandbox-exec) ja luo .app-pikakuvakkeita ~/Applications-kansioon. TCC ja Gatekeeper pätevät.',
    },
    wsl2: {
      title: 'Käyttö WSL2 / WSLg:ssä',
      body: 'Asenna Linux .deb-paketti tai x86_64 AppImage WSL2-jakeluusi. Toimii /mnt/wslg:n ja /dev/dxg:n kanssa.',
      debX64Button: '.deb (x86_64)',
      debArm64Button: '.deb (ARM64)',
      appImageButton: 'AppImage (x86_64)',
      noteTitle: 'Yhdistäminen Windowsin AI-palvelimiin',
      noteBody:
        'Jos Ollama tai LM Studio toimii Windowsin puolella, salli Windows-isännän IP-osoite, ellei peilattu verkko ole käytössä.',
    },
    allAssetsLink: 'Selaa kaikkia tiedostoja ja allekirjoituksia GitHubissa',
    firstMinuteTitle: 'Ensimmäiset 60 sekuntiasi',
    firstMinuteSteps: [
      {
        number: '1',
        title: 'Asenna ja avaa Sandbox-It',
        body: 'Käynnistä Sandbox-It ja vilkaise tarvittaessa Järjestelmä ja diagnostiikka -näkymää.',
      },
      {
        number: '2',
        title: 'Napsauta Lisää ja valitse sovellus',
        body: 'Luettelo tunnistaa suositut sovellukset automaattisesti ja ehdottaa tasapainoista tasoa.',
      },
      {
        number: '3',
        title: 'Käynnistä — tai lisää pikakuvake',
        body: 'Käynnistä nähdäksesi tapahtumat livenä tai lisää suojattu kuvake sovellusvalikkoon.',
      },
    ],
    linksTitle: 'Hyödylliset linkit',
    links: {
      github: 'Lähdekoodi GitHubissa',
      usage: 'Käyttöohje',
      architecture: 'Miten se toimii sisällä',
      runtime: 'sandbox-runtime -moottori',
    },
  },
};
