<h1 align="center">RUSTMIX</h1>

<p align="center"><strong>Screenshots (v3.9)</strong></p>

| Rust Mix | Rust VBN |
| :---: | :---: |
| ![Rust Mix channel controls](screenshots/v3.9-02-rustvbn.png) | ![Rust VBN network mixer](screenshots/v3.9-14-settings.png) |
| ![Rust Mix settings](screenshots/v3.9-01-rustmix.png) | ![Rust VBN settings](screenshots/v3.9-03-channel-controls.png) |

<p align="center"><strong><a href="#english">English</a> · <a href="#russian">Русский</a> · <a href="#spanish">Español</a> · <a href="#chinese">中文</a> · <a href="#portuguese">Português</a> · <a href="#german">Deutsch</a> · <a href="#japanese">日本語</a> · <a href="#korean">한국어</a></strong></p>

## Downloads and release notes

[Open GitHub Releases](https://github.com/QeniYT/RUSTMIX/releases)

| Version | Windows executable | Source archive |
| --- | --- | --- |
| [v4.1.0 — Bluetooth Audio Receiver](https://github.com/QeniYT/RUSTMIX/releases/tag/v4.1.0) | [RustMix-4.1.0.exe](https://github.com/QeniYT/RUSTMIX/releases/download/v4.1.0/RustMix-4.1.0.exe) | [RustMix-4.1.0-source.zip](https://github.com/QeniYT/RUSTMIX/releases/download/v4.1.0/RustMix-4.1.0-source.zip) |
| [v1.0.0 — UltraLite / First Release](https://github.com/QeniYT/RUSTMIX/releases/tag/v1.0.0) | [RustMixUltraLite.exe](https://github.com/QeniYT/RUSTMIX/releases/download/v1.0.0/RustMixUltraLite.exe) | [RustMix-source.zip](https://github.com/QeniYT/RUSTMIX/releases/download/v1.0.0/RustMix-source.zip) |

## English

Rust Mix is a Windows audio mixer written in Rust. It brings input control, audio processing, and output routing together in one desktop app.

- Control input volume and mute, and use Gate, EQ, and Compressor on channels.
- Route audio to available Windows devices and adjust the master level.
- Use the separate Rust VBN network mixer to send and receive audio over a local network. Rust VBN uses its own PCM stereo format, is not compatible with VBAN, and does not encrypt audio.
- Customize the interface with themes, hotkeys, system tray controls, interface sounds, and a small LCD with games and animations.

The virtual audio cable driver is currently unavailable because it requires a paid subscription. Rust Mix can still work with the audio devices available in Windows.

For Windows builds and source archives, see [GitHub Releases](https://github.com/QeniYT/RUSTMIX/releases). Release notes describe the changes in each build.

<h3 align="center">Support the project</h3>

<p align="center"><strong><a href="https://boosty.to/qeniyt/donate">💜 Donate on Boosty</a></strong> · <strong><a href="https://ko-fi.com/qeniyt">☕ Support on Ko-fi</a></strong></p>

## Russian

Rust Mix — аудиомикшер для Windows, написанный на Rust. В одном приложении собраны управление входами, обработка звука и маршрутизация на выходы.

- Регулируйте громкость и отключайте звук на входных каналах, используйте Gate, эквалайзер и компрессор.
- Направляйте звук на доступные устройства Windows и регулируйте общую громкость.
- Используйте отдельный сетевой микшер Rust VBN для передачи и приёма звука по локальной сети. Rust VBN использует собственный стереоформат PCM, несовместим с VBAN и передаёт звук без шифрования.
- Настраивайте интерфейс: темы, горячие клавиши, управление из системного трея, звуки интерфейса и небольшой LCD-экран с играми и анимациями.

Драйвер виртуального аудиокабеля сейчас недоступен, потому что для него нужна платная подписка. Rust Mix продолжает работать с доступными аудиоустройствами Windows.

Раздел для сборок приложения и архивов с исходным кодом: [GitHub Releases](https://github.com/QeniYT/RUSTMIX/releases). Изменения каждой версии описаны в заметках к выпуску.

<h3 align="center">Поддержать проект</h3>

<p align="center"><strong><a href="https://boosty.to/qeniyt/donate">💜 Поддержать на Boosty</a></strong> · <strong><a href="https://ko-fi.com/qeniyt">☕ Поддержать на Ko-fi</a></strong></p>

## Spanish

Rust Mix es un mezclador de audio para Windows escrito en Rust. Reúne en una sola aplicación el control de entradas, el procesamiento de audio y el enrutamiento de salidas.

- Ajusta el volumen y el silencio de cada entrada, y usa Gate, ecualizador y compresor.
- Envía el audio a los dispositivos disponibles de Windows y controla el volumen maestro.
- Usa el mezclador de red Rust VBN para enviar y recibir audio en una red local. Rust VBN utiliza su propio formato PCM estéreo, no es compatible con VBAN y transmite el audio sin cifrar.
- Personaliza la interfaz con temas, atajos de teclado, controles en la bandeja del sistema, sonidos y una pequeña pantalla LCD con juegos y animaciones.

El controlador del cable de audio virtual no está disponible actualmente porque requiere una suscripción de pago. Rust Mix puede seguir usando los dispositivos de audio disponibles en Windows.

Consulta [GitHub Releases](https://github.com/QeniYT/RUSTMIX/releases) para las compilaciones de Windows y los archivos de código fuente. Las notas de cada versión describen sus cambios.

<h3 align="center">Apoya el proyecto</h3>

<p align="center"><strong><a href="https://boosty.to/qeniyt/donate">💜 Donar en Boosty</a></strong> · <strong><a href="https://ko-fi.com/qeniyt">☕ Apoyar en Ko-fi</a></strong></p>

## Chinese

Rust Mix 是一款使用 Rust 编写的 Windows 音频混音器。它在一个桌面应用中整合输入控制、音频处理和输出路由。

- 调节各输入通道的音量和静音，并使用 Gate、均衡器和压缩器。
- 将音频路由到 Windows 中可用的设备，并调节主音量。
- 使用独立的 Rust VBN 网络混音器，通过局域网发送和接收音频。Rust VBN 使用自己的 PCM 立体声格式，与 VBAN 不兼容，且不会加密音频。
- 使用主题、快捷键、系统托盘控制、界面音效，以及带有小游戏和动画的小型 LCD 屏幕自定义界面。

虚拟音频线驱动目前无法使用，因为它需要付费订阅。Rust Mix 仍可使用 Windows 中可用的音频设备。

Windows 应用程序和源代码压缩包请查看 [GitHub Releases](https://github.com/QeniYT/RUSTMIX/releases)。各版本的发布说明介绍了相应的更改。

<h3 align="center">支持项目</h3>

<p align="center"><strong><a href="https://boosty.to/qeniyt/donate">💜 在 Boosty 上捐助</a></strong> · <strong><a href="https://ko-fi.com/qeniyt">☕ 在 Ko-fi 上支持</a></strong></p>

## Portuguese

Rust Mix é um mixer de áudio para Windows escrito em Rust. O aplicativo reúne o controle de entradas, o processamento de áudio e o roteamento de saídas em uma interface.

- Ajuste o volume e o mudo das entradas e use Gate, equalizador e compressor.
- Direcione o áudio para os dispositivos disponíveis no Windows e controle o volume mestre.
- Use o mixer de rede Rust VBN para enviar e receber áudio pela rede local. O Rust VBN usa seu próprio formato PCM estéreo, não é compatível com VBAN e transmite áudio sem criptografia.
- Personalize a interface com temas, atalhos, controles na bandeja do sistema, sons e uma pequena tela LCD com jogos e animações.

O driver de cabo de áudio virtual está indisponível no momento porque exige uma assinatura paga. O Rust Mix continua funcionando com os dispositivos de áudio disponíveis no Windows.

Consulte [GitHub Releases](https://github.com/QeniYT/RUSTMIX/releases) para as compilações do Windows e os arquivos de código-fonte. As notas de cada versão descrevem suas alterações.

<h3 align="center">Apoie o projeto</h3>

<p align="center"><strong><a href="https://boosty.to/qeniyt/donate">💜 Doar no Boosty</a></strong> · <strong><a href="https://ko-fi.com/qeniyt">☕ Apoiar no Ko-fi</a></strong></p>

## German

Rust Mix ist ein mit Rust entwickelter Audiomixer für Windows. Die Desktop-App vereint Eingangskontrolle, Audiobearbeitung und Ausgangsrouting.

- Lautstärke und Stummschaltung der Eingänge steuern sowie Gate, Equalizer und Kompressor verwenden.
- Audio an verfügbare Windows-Geräte weiterleiten und die Master-Lautstärke regeln.
- Mit dem separaten Rust-VBN-Netzwerkmixer Audio über das lokale Netzwerk senden und empfangen. Rust VBN verwendet ein eigenes PCM-Stereoformat, ist nicht mit VBAN kompatibel und überträgt Audio unverschlüsselt.
- Die Oberfläche mit Designs, Tastenkürzeln, Taskleistensteuerung, Interface-Sounds und einem kleinen LCD mit Spielen und Animationen anpassen.

Der Treiber für das virtuelle Audiokabel ist derzeit nicht verfügbar, da dafür ein kostenpflichtiges Abonnement erforderlich ist. Rust Mix kann weiterhin die verfügbaren Windows-Audiogeräte verwenden.

Windows-Builds und Quellcodearchive findest du im Bereich [GitHub Releases](https://github.com/QeniYT/RUSTMIX/releases). Die Versionshinweise beschreiben die jeweiligen Änderungen.

<h3 align="center">Projekt unterstützen</h3>

<p align="center"><strong><a href="https://boosty.to/qeniyt/donate">💜 Auf Boosty spenden</a></strong> · <strong><a href="https://ko-fi.com/qeniyt">☕ Auf Ko-fi unterstützen</a></strong></p>

## Japanese

Rust Mix は Rust で開発された Windows 向けオーディオミキサーです。入力の操作、音声処理、出力ルーティングをひとつのデスクトップアプリで行えます。

- 入力ごとの音量とミュートを調整し、Gate、イコライザー、コンプレッサーを使用できます。
- Windows で利用可能なデバイスへ音声をルーティングし、マスター音量を調整できます。
- 独立した Rust VBN ネットワークミキサーで、ローカルネットワークを通じて音声を送受信できます。Rust VBN は独自の PCM ステレオ形式を使用し、VBAN とは互換性がなく、音声は暗号化されません。
- テーマ、ホットキー、システムトレイ操作、インターフェース音、ゲームやアニメーションを表示する小型 LCD で画面をカスタマイズできます。

仮想オーディオケーブルのドライバーは有料サブスクリプションが必要なため、現在利用できません。Rust Mix は Windows で利用できるオーディオデバイスで引き続き動作します。

Windows アプリとソースコードのアーカイブについては [GitHub Releases](https://github.com/QeniYT/RUSTMIX/releases) を参照してください。各バージョンの変更内容はリリースノートに記載されています。

<h3 align="center">プロジェクトを支援</h3>

<p align="center"><strong><a href="https://boosty.to/qeniyt/donate">💜 Boosty で寄付</a></strong> · <strong><a href="https://ko-fi.com/qeniyt">☕ Ko-fi で支援</a></strong></p>

## Korean

Rust Mix는 Rust로 작성된 Windows 오디오 믹서입니다. 하나의 데스크톱 앱에서 입력 제어, 오디오 처리, 출력 라우팅을 할 수 있습니다.

- 입력별 볼륨과 음소거를 조절하고 Gate, 이퀄라이저, 컴프레서를 사용할 수 있습니다.
- Windows에서 사용할 수 있는 장치로 오디오를 보내고 마스터 볼륨을 조절할 수 있습니다.
- 별도의 Rust VBN 네트워크 믹서로 로컬 네트워크에서 오디오를 보내고 받을 수 있습니다. Rust VBN은 자체 PCM 스테레오 형식을 사용하고 VBAN과 호환되지 않으며, 오디오를 암호화하지 않습니다.
- 테마, 단축키, 시스템 트레이 제어, 인터페이스 사운드, 게임과 애니메이션이 있는 작은 LCD 화면으로 인터페이스를 꾸밀 수 있습니다.

가상 오디오 케이블 드라이버는 유료 구독이 필요해 현재 사용할 수 없습니다. Rust Mix는 Windows에서 사용 가능한 오디오 장치로 계속 작동합니다.

Windows 앱 빌드 및 소스 코드 아카이브는 [GitHub Releases](https://github.com/QeniYT/RUSTMIX/releases) 섹션을 참고하세요. 각 버전의 변경 사항은 릴리스 노트에 설명되어 있습니다.

<h3 align="center">프로젝트 후원</h3>

<p align="center"><strong><a href="https://boosty.to/qeniyt/donate">💜 Boosty에서 후원</a></strong> · <strong><a href="https://ko-fi.com/qeniyt">☕ Ko-fi에서 후원</a></strong></p>

<h2 align="center">RustMix UltraLite</h2>

<p align="center"><strong>English:</strong> RustMix UltraLite is a separate lightweight build for users who want a more compact alternative. See the <a href="https://github.com/QeniYT/RUSTMIX/releases/tag/v1.0.0">v1.0.0 release notes</a> for <code>RustMixUltraLite.exe</code> and the original source archive.</p>

<p align="center"><strong>Русский:</strong> RustMix UltraLite — отдельная облегчённая сборка для тех, кому нужен более компактный вариант. См. <a href="https://github.com/QeniYT/RUSTMIX/releases/tag/v1.0.0">описание версии v1.0.0</a> для <code>RustMixUltraLite.exe</code> и исходного архива.</p>

<p align="center"><strong>Español:</strong> RustMix UltraLite es una compilación ligera e independiente para quienes prefieren una alternativa más compacta. Consulta las <a href="https://github.com/QeniYT/RUSTMIX/releases/tag/v1.0.0">notas de v1.0.0</a> para <code>RustMixUltraLite.exe</code> y el archivo de código fuente original.</p>

<p align="center"><strong>中文：</strong> RustMix UltraLite 是一个独立的轻量构建版本，适合需要更精简选择的用户。<code>RustMixUltraLite.exe</code> 和原始源代码压缩包的信息见 <a href="https://github.com/QeniYT/RUSTMIX/releases/tag/v1.0.0">v1.0.0 发布说明</a>。</p>

<p align="center"><strong>Português:</strong> RustMix UltraLite é uma compilação leve e separada para quem prefere uma alternativa mais compacta. Consulte as <a href="https://github.com/QeniYT/RUSTMIX/releases/tag/v1.0.0">notas da versão v1.0.0</a> para <code>RustMixUltraLite.exe</code> e o arquivo de código-fonte original.</p>

<p align="center"><strong>Deutsch:</strong> RustMix UltraLite ist eine separate, schlanke Version für alle, die eine kompaktere Alternative möchten. Informationen zu <code>RustMixUltraLite.exe</code> und zum ursprünglichen Quellcodearchiv stehen in den <a href="https://github.com/QeniYT/RUSTMIX/releases/tag/v1.0.0">Versionshinweisen zu v1.0.0</a>.</p>

<p align="center"><strong>日本語：</strong> RustMix UltraLite は、よりコンパクトな選択肢を求める方向けの独立した軽量ビルドです。<code>RustMixUltraLite.exe</code> と元のソースコードのアーカイブについては <a href="https://github.com/QeniYT/RUSTMIX/releases/tag/v1.0.0">v1.0.0 リリースノート</a> を参照してください。</p>

<p align="center"><strong>한국어:</strong> RustMix UltraLite는 더 간결한 대안을 원하는 사용자를 위한 별도의 경량 빌드입니다. <code>RustMixUltraLite.exe</code> 및 원본 소스 코드 아카이브는 <a href="https://github.com/QeniYT/RUSTMIX/releases/tag/v1.0.0">v1.0.0 릴리스 노트</a>를 참고하세요.</p>
