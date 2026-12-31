# RUSTMIX

**Screenshots (v3.9)**

| Rust Mix | Rust VBN |
| :---: | :---: |
| ![Rust Mix channel controls](https://bitbucket.org/qeniyt/rustmix/downloads/v3.9-02-rustvbn.webp) | ![Rust VBN network mixer](https://bitbucket.org/qeniyt/rustmix/downloads/v3.9-14-settings.webp) |
| ![Rust Mix settings](https://bitbucket.org/qeniyt/rustmix/downloads/v3.9-01-rustmix.webp) | ![Rust VBN settings](https://bitbucket.org/qeniyt/rustmix/downloads/v3.9-03-channel-controls.webp) |

| [English](#markdown-header-english) В· [Р СѓСЃСЃРєРёР№](#markdown-header-russian) В· [EspaГ±ol](#markdown-header-spanish) В· [дё­ж–‡](#markdown-header-chinese) В· [PortuguГЄs](#markdown-header-portuguese) В· [Deutsch](#markdown-header-german) В· [ж—Ґжњ¬иЄћ](#markdown-header-japanese) В· [н•њкµ­м–ґ](#markdown-header-korean) |
| :---: |

## Downloads and release notes

[Open Bitbucket Downloads](https://bitbucket.org/qeniyt/rustmix/downloads/)

| Version | Windows executable | Source archive |
| --- | --- | --- |
| [v4.1.0 вЂ” Bluetooth Audio Receiver](releases/v4.1.0.md) | [RustMix-4.1.0.exe](https://bitbucket.org/qeniyt/rustmix/downloads/RustMix-4.1.0.exe) | [RustMix-4.1.0-source.zip](https://bitbucket.org/qeniyt/rustmix/downloads/RustMix-4.1.0-source.zip) |
| [v1.0.0 вЂ” UltraLite / First Release](releases/v1.0.0.md) | [RustMixUltraLite.exe](https://bitbucket.org/qeniyt/rustmix/downloads/RustMixUltraLite.exe) | [RustMix-source.zip](https://bitbucket.org/qeniyt/rustmix/downloads/RustMix-source.zip) |

## English

Rust Mix is a Windows audio mixer written in Rust. It brings input control, audio processing, and output routing together in one desktop app.

- Control input volume and mute, and use Gate, EQ, and Compressor on channels.
- Route audio to available Windows devices and adjust the master level.
- Use the separate Rust VBN network mixer to send and receive audio over a local network. Rust VBN uses its own PCM stereo format, is not compatible with VBAN, and does not encrypt audio.
- Customize the interface with themes, hotkeys, system tray controls, interface sounds, and a small LCD with games and animations.

The virtual audio cable driver is currently unavailable because it requires a paid subscription. Rust Mix can still work with the audio devices available in Windows.

For Windows builds and source archives, see [Bitbucket Downloads](https://bitbucket.org/qeniyt/rustmix/downloads/). Release notes describe the changes in each build.

### Support the project

| **[рџ’њ Donate on Boosty](https://boosty.to/qeniyt/donate)** В· **[в• Support on Ko-fi](https://ko-fi.com/qeniyt)** |
| :---: |

## Russian

Rust Mix вЂ” Р°СѓРґРёРѕРјРёРєС€РµСЂ РґР»СЏ Windows, РЅР°РїРёСЃР°РЅРЅС‹Р№ РЅР° Rust. Р’ РѕРґРЅРѕРј РїСЂРёР»РѕР¶РµРЅРёРё СЃРѕР±СЂР°РЅС‹ СѓРїСЂР°РІР»РµРЅРёРµ РІС…РѕРґР°РјРё, РѕР±СЂР°Р±РѕС‚РєР° Р·РІСѓРєР° Рё РјР°СЂС€СЂСѓС‚РёР·Р°С†РёСЏ РЅР° РІС‹С…РѕРґС‹.

- Р РµРіСѓР»РёСЂСѓР№С‚Рµ РіСЂРѕРјРєРѕСЃС‚СЊ Рё РѕС‚РєР»СЋС‡Р°Р№С‚Рµ Р·РІСѓРє РЅР° РІС…РѕРґРЅС‹С… РєР°РЅР°Р»Р°С…, РёСЃРїРѕР»СЊР·СѓР№С‚Рµ Gate, СЌРєРІР°Р»Р°Р№Р·РµСЂ Рё РєРѕРјРїСЂРµСЃСЃРѕСЂ.
- РќР°РїСЂР°РІР»СЏР№С‚Рµ Р·РІСѓРє РЅР° РґРѕСЃС‚СѓРїРЅС‹Рµ СѓСЃС‚СЂРѕР№СЃС‚РІР° Windows Рё СЂРµРіСѓР»РёСЂСѓР№С‚Рµ РѕР±С‰СѓСЋ РіСЂРѕРјРєРѕСЃС‚СЊ.
- РСЃРїРѕР»СЊР·СѓР№С‚Рµ РѕС‚РґРµР»СЊРЅС‹Р№ СЃРµС‚РµРІРѕР№ РјРёРєС€РµСЂ Rust VBN РґР»СЏ РїРµСЂРµРґР°С‡Рё Рё РїСЂРёС‘РјР° Р·РІСѓРєР° РїРѕ Р»РѕРєР°Р»СЊРЅРѕР№ СЃРµС‚Рё. Rust VBN РёСЃРїРѕР»СЊР·СѓРµС‚ СЃРѕР±СЃС‚РІРµРЅРЅС‹Р№ СЃС‚РµСЂРµРѕС„РѕСЂРјР°С‚ PCM, РЅРµСЃРѕРІРјРµСЃС‚РёРј СЃ VBAN Рё РїРµСЂРµРґР°С‘С‚ Р·РІСѓРє Р±РµР· С€РёС„СЂРѕРІР°РЅРёСЏ.
- РќР°СЃС‚СЂР°РёРІР°Р№С‚Рµ РёРЅС‚РµСЂС„РµР№СЃ: С‚РµРјС‹, РіРѕСЂСЏС‡РёРµ РєР»Р°РІРёС€Рё, СѓРїСЂР°РІР»РµРЅРёРµ РёР· СЃРёСЃС‚РµРјРЅРѕРіРѕ С‚СЂРµСЏ, Р·РІСѓРєРё РёРЅС‚РµСЂС„РµР№СЃР° Рё РЅРµР±РѕР»СЊС€РѕР№ LCD-СЌРєСЂР°РЅ СЃ РёРіСЂР°РјРё Рё Р°РЅРёРјР°С†РёСЏРјРё.

Р”СЂР°Р№РІРµСЂ РІРёСЂС‚СѓР°Р»СЊРЅРѕРіРѕ Р°СѓРґРёРѕРєР°Р±РµР»СЏ СЃРµР№С‡Р°СЃ РЅРµРґРѕСЃС‚СѓРїРµРЅ, РїРѕС‚РѕРјСѓ С‡С‚Рѕ РґР»СЏ РЅРµРіРѕ РЅСѓР¶РЅР° РїР»Р°С‚РЅР°СЏ РїРѕРґРїРёСЃРєР°. Rust Mix РїСЂРѕРґРѕР»Р¶Р°РµС‚ СЂР°Р±РѕС‚Р°С‚СЊ СЃ РґРѕСЃС‚СѓРїРЅС‹РјРё Р°СѓРґРёРѕСѓСЃС‚СЂРѕР№СЃС‚РІР°РјРё Windows.

Р Р°Р·РґРµР» РґР»СЏ СЃР±РѕСЂРѕРє РїСЂРёР»РѕР¶РµРЅРёСЏ Рё Р°СЂС…РёРІРѕРІ СЃ РёСЃС…РѕРґРЅС‹Рј РєРѕРґРѕРј: [Bitbucket Downloads](https://bitbucket.org/qeniyt/rustmix/downloads/). РР·РјРµРЅРµРЅРёСЏ РєР°Р¶РґРѕР№ РІРµСЂСЃРёРё РѕРїРёСЃР°РЅС‹ РІ Р·Р°РјРµС‚РєР°С… Рє РІС‹РїСѓСЃРєСѓ.

### РџРѕРґРґРµСЂР¶Р°С‚СЊ РїСЂРѕРµРєС‚

| **[рџ’њ РџРѕРґРґРµСЂР¶Р°С‚СЊ РЅР° Boosty](https://boosty.to/qeniyt/donate)** В· **[в• РџРѕРґРґРµСЂР¶Р°С‚СЊ РЅР° Ko-fi](https://ko-fi.com/qeniyt)** |
| :---: |

## Spanish

Rust Mix es un mezclador de audio para Windows escrito en Rust. ReГєne en una sola aplicaciГіn el control de entradas, el procesamiento de audio y el enrutamiento de salidas.

- Ajusta el volumen y el silencio de cada entrada, y usa Gate, ecualizador y compresor.
- EnvГ­a el audio a los dispositivos disponibles de Windows y controla el volumen maestro.
- Usa el mezclador de red Rust VBN para enviar y recibir audio en una red local. Rust VBN utiliza su propio formato PCM estГ©reo, no es compatible con VBAN y transmite el audio sin cifrar.
- Personaliza la interfaz con temas, atajos de teclado, controles en la bandeja del sistema, sonidos y una pequeГ±a pantalla LCD con juegos y animaciones.

El controlador del cable de audio virtual no estГЎ disponible actualmente porque requiere una suscripciГіn de pago. Rust Mix puede seguir usando los dispositivos de audio disponibles en Windows.

Consulta [Bitbucket Downloads](https://bitbucket.org/qeniyt/rustmix/downloads/) para las compilaciones de Windows y los archivos de cГіdigo fuente. Las notas de cada versiГіn describen sus cambios.

### Apoya el proyecto

| **[рџ’њ Donar en Boosty](https://boosty.to/qeniyt/donate)** В· **[в• Apoyar en Ko-fi](https://ko-fi.com/qeniyt)** |
| :---: |

## Chinese

Rust Mix жЇдёЂж¬ѕдЅїз”Ё Rust зј–е†™зљ„ Windows йџійў‘ж··йџіе™ЁгЂ‚е®ѓењЁдёЂдёЄжЎЊйќўеє”з”Ёдё­ж•ґеђ€иѕ“е…ҐжЋ§е€¶гЂЃйџійў‘е¤„зђ†е’Њиѕ“е‡єи·Їз”±гЂ‚

- и°ѓиЉ‚еђ„иѕ“е…ҐйЂљйЃ“зљ„йџій‡Џе’Њйќ™йџіпјЊе№¶дЅїз”Ё GateгЂЃеќ‡иЎЎе™Ёе’ЊеЋ‹зј©е™ЁгЂ‚
- е°†йџійў‘и·Їз”±е€° Windows дё­еЏЇз”Ёзљ„и®ѕе¤‡пјЊе№¶и°ѓиЉ‚дё»йџій‡ЏгЂ‚
- дЅїз”Ёз‹¬з«‹зљ„ Rust VBN зЅ‘з»њж··йџіе™ЁпјЊйЂљиї‡е±ЂеџџзЅ‘еЏ‘йЂЃе’ЊжЋҐж”¶йџійў‘гЂ‚Rust VBN дЅїз”Ёи‡Єе·±зљ„ PCM з«‹дЅ“еЈ°ж јејЏпјЊдёЋ VBAN дёЌе…је®№пјЊдё”дёЌдјљеЉ еЇ†йџійў‘гЂ‚
- дЅїз”Ёдё»йўгЂЃеї«жЌ·й”®гЂЃзі»з»џж‰з›жЋ§е€¶гЂЃз•Њйќўйџіж•€пјЊд»ҐеЏЉеё¦жњ‰е°Џжёёж€Џе’ЊеЉЁз”»зљ„е°Џећ‹ LCD е±Џе№•и‡Єе®љд№‰з•ЊйќўгЂ‚

и™љж‹џйџійў‘зєїй©±еЉЁз›®е‰Ќж— жі•дЅїз”ЁпјЊе› дёєе®ѓйњЂи¦Ѓд»иґ№и®ўй…гЂ‚Rust Mix д»ЌеЏЇдЅїз”Ё Windows дё­еЏЇз”Ёзљ„йџійў‘и®ѕе¤‡гЂ‚

Windows еє”з”ЁзЁ‹еєЏе’Њжєђд»Јз ЃеЋ‹зј©еЊ…иЇ·жџҐзњ‹ [Bitbucket Downloads](https://bitbucket.org/qeniyt/rustmix/downloads/)гЂ‚еђ„з‰€жњ¬зљ„еЏ‘еёѓиЇґжЋд»‹з»Ќдє†з›ёеє”зљ„ж›ґж”№гЂ‚

### ж”ЇжЊЃйЎ№з›®

| **[рџ’њ ењЁ Boosty дёЉжЌђеЉ©](https://boosty.to/qeniyt/donate)** В· **[в• ењЁ Ko-fi дёЉж”ЇжЊЃ](https://ko-fi.com/qeniyt)** |
| :---: |

## Portuguese

Rust Mix Г© um mixer de ГЎudio para Windows escrito em Rust. O aplicativo reГєne o controle de entradas, o processamento de ГЎudio e o roteamento de saГ­das em uma interface.

- Ajuste o volume e o mudo das entradas e use Gate, equalizador e compressor.
- Direcione o ГЎudio para os dispositivos disponГ­veis no Windows e controle o volume mestre.
- Use o mixer de rede Rust VBN para enviar e receber ГЎudio pela rede local. O Rust VBN usa seu prГіprio formato PCM estГ©reo, nГЈo Г© compatГ­vel com VBAN e transmite ГЎudio sem criptografia.
- Personalize a interface com temas, atalhos, controles na bandeja do sistema, sons e uma pequena tela LCD com jogos e animaГ§Гµes.

O driver de cabo de ГЎudio virtual estГЎ indisponГ­vel no momento porque exige uma assinatura paga. O Rust Mix continua funcionando com os dispositivos de ГЎudio disponГ­veis no Windows.

Consulte [Bitbucket Downloads](https://bitbucket.org/qeniyt/rustmix/downloads/) para as compilaГ§Гµes do Windows e os arquivos de cГіdigo-fonte. As notas de cada versГЈo descrevem suas alteraГ§Гµes.

### Apoie o projeto

| **[рџ’њ Doar no Boosty](https://boosty.to/qeniyt/donate)** В· **[в• Apoiar no Ko-fi](https://ko-fi.com/qeniyt)** |
| :---: |

## German

Rust Mix ist ein mit Rust entwickelter Audiomixer fГјr Windows. Die Desktop-App vereint Eingangskontrolle, Audiobearbeitung und Ausgangsrouting.

- LautstГ¤rke und Stummschaltung der EingГ¤nge steuern sowie Gate, Equalizer und Kompressor verwenden.
- Audio an verfГјgbare Windows-GerГ¤te weiterleiten und die Master-LautstГ¤rke regeln.
- Mit dem separaten Rust-VBN-Netzwerkmixer Audio Гјber das lokale Netzwerk senden und empfangen. Rust VBN verwendet ein eigenes PCM-Stereoformat, ist nicht mit VBAN kompatibel und ГјbertrГ¤gt Audio unverschlГјsselt.
- Die OberflГ¤che mit Designs, TastenkГјrzeln, Taskleistensteuerung, Interface-Sounds und einem kleinen LCD mit Spielen und Animationen anpassen.

Der Treiber fГјr das virtuelle Audiokabel ist derzeit nicht verfГјgbar, da dafГјr ein kostenpflichtiges Abonnement erforderlich ist. Rust Mix kann weiterhin die verfГјgbaren Windows-AudiogerГ¤te verwenden.

Windows-Builds und Quellcodearchive findest du im Bereich [Bitbucket Downloads](https://bitbucket.org/qeniyt/rustmix/downloads/). Die Versionshinweise beschreiben die jeweiligen Г„nderungen.

### Projekt unterstГјtzen

| **[рџ’њ Auf Boosty spenden](https://boosty.to/qeniyt/donate)** В· **[в• Auf Ko-fi unterstГјtzen](https://ko-fi.com/qeniyt)** |
| :---: |

## Japanese

Rust Mix гЃЇ Rust гЃ§й–‹з™єгЃ•г‚ЊгЃџ Windows еђ‘гЃ‘г‚Єгѓјгѓ‡г‚Јг‚Єгѓџг‚­г‚µгѓјгЃ§гЃ™гЂ‚е…ҐеЉ›гЃ®ж“ЌдЅњгЂЃйџіеЈ°е‡¦зђ†гЂЃе‡єеЉ›гѓ«гѓјгѓ†г‚Јгѓіг‚°г‚’гЃІгЃЁгЃ¤гЃ®гѓ‡г‚№г‚Їгѓ€гѓѓгѓ—г‚ўгѓ—гѓЄгЃ§иЎЊгЃ€гЃѕгЃ™гЂ‚

- е…ҐеЉ›гЃ”гЃЁгЃ®йџій‡ЏгЃЁгѓџгѓҐгѓјгѓ€г‚’иЄїж•ґгЃ—гЂЃGateгЂЃг‚¤г‚ігѓ©г‚¤г‚¶гѓјгЂЃг‚ігѓігѓ—гѓ¬гѓѓг‚µгѓјг‚’дЅїз”ЁгЃ§гЃЌгЃѕгЃ™гЂ‚
- Windows гЃ§е€©з”ЁеЏЇиѓЅгЃЄгѓ‡гѓђг‚¤г‚№гЃёйџіеЈ°г‚’гѓ«гѓјгѓ†г‚Јгѓіг‚°гЃ—гЂЃгѓћг‚№г‚їгѓјйџій‡Џг‚’иЄїж•ґгЃ§гЃЌгЃѕгЃ™гЂ‚
- з‹¬з«‹гЃ—гЃџ Rust VBN гѓЌгѓѓгѓ€гѓЇгѓјг‚Їгѓџг‚­г‚µгѓјгЃ§гЂЃгѓ­гѓјг‚«гѓ«гѓЌгѓѓгѓ€гѓЇгѓјг‚Їг‚’йЂљгЃгЃ¦йџіеЈ°г‚’йЂЃеЏ—дїЎгЃ§гЃЌгЃѕгЃ™гЂ‚Rust VBN гЃЇз‹¬и‡ЄгЃ® PCM г‚№гѓ†гѓ¬г‚ЄеЅўејЏг‚’дЅїз”ЁгЃ—гЂЃVBAN гЃЁгЃЇдє’жЏ›жЂ§гЃЊгЃЄгЃЏгЂЃйџіеЈ°гЃЇжљ—еЏ·еЊ–гЃ•г‚ЊгЃѕгЃ›г‚“гЂ‚
- гѓ†гѓјгѓћгЂЃгѓ›гѓѓгѓ€г‚­гѓјгЂЃг‚·г‚№гѓ†гѓ гѓ€гѓ¬г‚¤ж“ЌдЅњгЂЃг‚¤гѓіг‚їгѓјгѓ•г‚§гѓјг‚№йџігЂЃг‚Ігѓјгѓ г‚„г‚ўгѓ‹гѓЎгѓјг‚·гѓ§гѓіг‚’иЎЁз¤єгЃ™г‚‹е°Џећ‹ LCD гЃ§з”»йќўг‚’г‚«г‚№г‚їгѓћг‚¤г‚єгЃ§гЃЌгЃѕгЃ™гЂ‚

д»®жѓіг‚Єгѓјгѓ‡г‚Јг‚Єг‚±гѓјгѓ–гѓ«гЃ®гѓ‰гѓ©г‚¤гѓђгѓјгЃЇжњ‰ж–™г‚µгѓ–г‚№г‚ЇгѓЄгѓ—г‚·гѓ§гѓігЃЊеї…и¦ЃгЃЄгЃџг‚ЃгЂЃзЏѕењЁе€©з”ЁгЃ§гЃЌгЃѕгЃ›г‚“гЂ‚Rust Mix гЃЇ Windows гЃ§е€©з”ЁгЃ§гЃЌг‚‹г‚Єгѓјгѓ‡г‚Јг‚Єгѓ‡гѓђг‚¤г‚№гЃ§еј•гЃЌз¶љгЃЌе‹•дЅњгЃ—гЃѕгЃ™гЂ‚

Windows г‚ўгѓ—гѓЄгЃЁг‚Ѕгѓјг‚№г‚ігѓјгѓ‰гЃ®г‚ўгѓјг‚«г‚¤гѓ–гЃ«гЃ¤гЃ„гЃ¦гЃЇ [Bitbucket Downloads](https://bitbucket.org/qeniyt/rustmix/downloads/) г‚’еЏ‚з…§гЃ—гЃ¦гЃЏгЃ гЃ•гЃ„гЂ‚еђ„гѓђгѓјг‚ёгѓ§гѓігЃ®е¤‰ж›ґе†…е®№гЃЇгѓЄгѓЄгѓјг‚№гѓЋгѓјгѓ€гЃ«иЁиј‰гЃ•г‚ЊгЃ¦гЃ„гЃѕгЃ™гЂ‚

### гѓ—гѓ­г‚ёг‚§г‚Їгѓ€г‚’ж”ЇжЏґ

| **[рџ’њ Boosty гЃ§еЇ„д»](https://boosty.to/qeniyt/donate)** В· **[в• Ko-fi гЃ§ж”ЇжЏґ](https://ko-fi.com/qeniyt)** |
| :---: |

## Korean

Rust MixлЉ” RustлЎњ мћ‘м„±лђњ Windows м¤л””м¤ лЇ№м„њмћ…л‹€л‹¤. н•л‚мќ лЌ°мЉ¤нЃ¬н†± м•±м—ђм„њ мћ…л Ґ м њм–ґ, м¤л””м¤ мІл¦¬, м¶њл Ґ лќјмљ°нЊ…мќ„ н•  м€ мћ€мЉµл‹€л‹¤.

- мћ…л Ґлі„ ліјлҐЁкіј мќЊм†Њк±°лҐј мЎ°м €н•кі  Gate, мќґнЂ„лќјмќґм Ђ, м»ґн”„л €м„њлҐј м‚¬мљ©н•  м€ мћ€мЉµл‹€л‹¤.
- Windowsм—ђм„њ м‚¬мљ©н•  м€ мћ€лЉ” мћҐм№лЎњ м¤л””м¤лҐј ліґл‚ґкі  л§€мЉ¤н„° ліјлҐЁмќ„ мЎ°м €н•  м€ мћ€мЉµл‹€л‹¤.
- лі„лЏ„мќ Rust VBN л„¤нЉём›ЊнЃ¬ лЇ№м„њлЎњ лЎњм»¬ л„¤нЉём›ЊнЃ¬м—ђм„њ м¤л””м¤лҐј ліґл‚ґкі  л°›мќ„ м€ мћ€мЉµл‹€л‹¤. Rust VBNмќЂ мћђмІґ PCM мЉ¤н…Њл €м¤ н•м‹ќмќ„ м‚¬мљ©н•кі  VBANкіј нён™лђм§Ђ м•Љмњјл©°, м¤л””м¤лҐј м•”нён™”н•м§Ђ м•ЉмЉµл‹€л‹¤.
- н…Њл§€, л‹Ём¶•н‚¤, м‹њмЉ¤н…њ нЉёл €мќґ м њм–ґ, мќён„°нЋмќґмЉ¤ м‚¬мљґл“њ, кІЊмћ„кіј м• л‹€л©”мќґм…мќґ мћ€лЉ” мћ‘мќЂ LCD н™”л©ґмњјлЎњ мќён„°нЋмќґмЉ¤лҐј кѕёл°Ђ м€ мћ€мЉµл‹€л‹¤.

к°ЂмѓЃ м¤л””м¤ мјЂмќґлё” л“њлќјмќґлІ„лЉ” мњ лЈЊ кµ¬лЏ…мќґ н•„мљ”н•ґ н„мћ¬ м‚¬мљ©н•  м€ м—†мЉµл‹€л‹¤. Rust MixлЉ” Windowsм—ђм„њ м‚¬мљ© к°ЂлЉҐн•њ м¤л””м¤ мћҐм№лЎњ кі„м†Ќ мћ‘лЏ™н•©л‹€л‹¤.

Windows м•± л№Њл“њ л°Џ м†ЊмЉ¤ мЅ”л“њ м•„м№ґмќґлёЊлЉ” [Bitbucket Downloads](https://bitbucket.org/qeniyt/rustmix/downloads/) м„№м…мќ„ м°ёкі н•м„ёмљ”. к°Ѓ лІ„м „мќ ліЂкІЅ м‚¬н•­мќЂ л¦ґл¦¬мЉ¤ л…ёнЉём—ђ м„¤лЄ…лђм–ґ мћ€мЉµл‹€л‹¤.

### н”„лЎњм ќнЉё н›„м›ђ

| **[рџ’њ Boostyм—ђм„њ н›„м›ђ](https://boosty.to/qeniyt/donate)** В· **[в• Ko-fiм—ђм„њ н›„м›ђ](https://ko-fi.com/qeniyt)** |
| :---: |

## RustMix UltraLite

**English:** RustMix UltraLite is a separate lightweight build for users who want a more compact alternative. See the [v1.0.0 release notes](releases/v1.0.0.md) for `RustMixUltraLite.exe` and the original source archive.

**Р СѓСЃСЃРєРёР№:** RustMix UltraLite вЂ” РѕС‚РґРµР»СЊРЅР°СЏ РѕР±Р»РµРіС‡С‘РЅРЅР°СЏ СЃР±РѕСЂРєР° РґР»СЏ С‚РµС…, РєРѕРјСѓ РЅСѓР¶РµРЅ Р±РѕР»РµРµ РєРѕРјРїР°РєС‚РЅС‹Р№ РІР°СЂРёР°РЅС‚. РЎРј. [РѕРїРёСЃР°РЅРёРµ РІРµСЂСЃРёРё v1.0.0](releases/v1.0.0.md) РґР»СЏ `RustMixUltraLite.exe` Рё РёСЃС…РѕРґРЅРѕРіРѕ Р°СЂС…РёРІР°.

**EspaГ±ol:** RustMix UltraLite es una compilaciГіn ligera e independiente para quienes prefieren una alternativa mГЎs compacta. Consulta las [notas de v1.0.0](releases/v1.0.0.md) para `RustMixUltraLite.exe` y el archivo de cГіdigo fuente original.

**дё­ж–‡пјљ** RustMix UltraLite жЇдёЂдёЄз‹¬з«‹зљ„иЅ»й‡Џжћ„е»єз‰€жњ¬пјЊйЂ‚еђ€йњЂи¦Ѓж›ґзІѕз®ЂйЂ‰ж‹©зљ„з”Ёж€·гЂ‚`RustMixUltraLite.exe` е’ЊеЋџе§‹жєђд»Јз ЃеЋ‹зј©еЊ…зљ„дїЎжЃЇи§Ѓ [v1.0.0 еЏ‘еёѓиЇґжЋ](releases/v1.0.0.md)гЂ‚

**PortuguГЄs:** RustMix UltraLite Г© uma compilaГ§ГЈo leve e separada para quem prefere uma alternativa mais compacta. Consulte as [notas da versГЈo v1.0.0](releases/v1.0.0.md) para `RustMixUltraLite.exe` e o arquivo de cГіdigo-fonte original.

**Deutsch:** RustMix UltraLite ist eine separate, schlanke Version fГјr alle, die eine kompaktere Alternative mГ¶chten. Informationen zu `RustMixUltraLite.exe` und zum ursprГјnglichen Quellcodearchiv stehen in den [Versionshinweisen zu v1.0.0](releases/v1.0.0.md).

**ж—Ґжњ¬иЄћпјљ** RustMix UltraLite гЃЇгЂЃг‚€г‚Љг‚ігѓігѓ‘г‚Їгѓ€гЃЄйЃёжЉћи‚ўг‚’ж±‚г‚Ѓг‚‹ж–№еђ‘гЃ‘гЃ®з‹¬з«‹гЃ—гЃџи»Ѕй‡Џгѓ“гѓ«гѓ‰гЃ§гЃ™гЂ‚`RustMixUltraLite.exe` гЃЁе…ѓгЃ®г‚Ѕгѓјг‚№г‚ігѓјгѓ‰гЃ®г‚ўгѓјг‚«г‚¤гѓ–гЃ«гЃ¤гЃ„гЃ¦гЃЇ [v1.0.0 гѓЄгѓЄгѓјг‚№гѓЋгѓјгѓ€](releases/v1.0.0.md) г‚’еЏ‚з…§гЃ—гЃ¦гЃЏгЃ гЃ•гЃ„гЂ‚

**н•њкµ­м–ґ:** RustMix UltraLiteлЉ” лЌ” к°„кІ°н•њ лЊЂм•€мќ„ м›ђн•лЉ” м‚¬мљ©мћђлҐј мњ„н•њ лі„лЏ„мќ кІЅлџ‰ л№Њл“њмћ…л‹€л‹¤. `RustMixUltraLite.exe` л°Џ м›ђліё м†ЊмЉ¤ мЅ”л“њ м•„м№ґмќґлёЊлЉ” [v1.0.0 л¦ґл¦¬мЉ¤ л…ёнЉё](releases/v1.0.0.md)лҐј м°ёкі н•м„ёмљ”.

Search

Translate

AI search

Preview
