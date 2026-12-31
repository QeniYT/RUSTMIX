# RUSTMIX 4.1.0

Rust Mix is a Windows audio mixer with a separate Rust VBN network mixer and a BTR Bluetooth audio receiver.

## Run

Open `RustMix-4.1.0.exe`. Close any previous version from its system tray menu before launching the new one. Settings are stored in `%LOCALAPPDATA%/RustMix/config.json`, or in `rustmix-config.json` next to the executable for portable use.

## Updates

Rust Mix checks GitHub Releases in the background. When a newer version is available, a green update button appears beside Settings. Clicking it downloads the release `.exe`, verifies its SHA-256 digest from GitHub Release metadata, closes the app, replaces the executable, and starts the new version. If a release has no verifiable `.exe`, or Windows prevents replacement, Rust Mix opens the release page for a manual download.

Attach a Windows `.exe` to each GitHub Release for one-click updates. Users upgrading from Rust Mix 3.9 must install version 4.0 manually once; release update checks were introduced in version 4.0.

## Rust Mix outputs

Outputs 1 and 2 receive the shared mix from channels 1–6. Output 3 receives channel 7 only, and output 4 receives channel 8 only. Channels 7 and 8 are not added to the shared mix. The Rust Mix master controls all four outputs.

Rust VBN has its own routing, outputs, and master. Rust Mix and Rust VBN channels are not mixed together.

## Rust Mix and Rust VBN

Rust Mix settings open in the compact window. The RUSTVBN button opens the wide network mixer. Each mixer has its own inputs, four outputs, and master. Start and Stop control the mixer currently open. The return button is labeled `RUSTMIX`.

Rust VBN has four channels. Incoming and outgoing channels are selected independently. Each has its own volume control. Click a stream's channel button to enable or disable that stream. For an incoming stream, choose a local device or another participant's stream. Output N receives the processed audio from channel N, including the master level.

1. On both computers, enable the Rust VBN service and click Search.
2. In an incoming stream row, select a participant and channel number. To enter an address manually, click `IP : PORT` and enter `IPv4:port#channel`, for example `192.168.1.20:49832#1`.
3. For an outgoing stream, select a participant or enter an IPv4 address and port, then enable sending.
4. Click Start in Rust VBN. The receive status shows recently received packets; the send status shows successful packet transmission. The incoming sample rate appears when packets arrive.

Rust VBN uses its own PCM stereo format and is not compatible with VBAN. Network audio is not encrypted. Sending audio to another application through a virtual audio cable requires the driver to be installed.

When loading an older configuration, channels 5–8 are moved to a separate VBN mixer and network sources in the regular mixer are disabled. The two mixers' settings are stored separately.

## BTR Bluetooth audio receiver

BTR is available from the bottom bar in Rust Mix. Pair a phone or tablet in Windows Bluetooth settings, then use Pair or Scan in BTR and connect the device. Up to two sources can be connected at the same time. BTR uses Windows `AudioPlaybackConnection` and requires Windows 10 version 2004 or later. It receives media audio. Phone microphone and call audio require separate Windows Hands-Free support.

BTR sends audio to the current Windows output. The Sound Settings button opens the Windows page where you can choose headphones, speakers, or another active output. That selection applies to Windows audio generally.

## Build

On Windows with Rust and the MSVC/Windows SDK toolchain, run:

```powershell
cargo build --release --locked
cargo test --locked
```

Visual previews require `RUSTMIX_PREVIEW_DIR` and can be generated with:

```powershell
cargo test --locked render_previews -- --ignored
```

Audio tests using physical devices require an available audio output. Audio transfer between two physical computers must be verified separately.

JetBrains Mono is included under the SIL Open Font License in `assets/OFL.txt`.

## Interface sounds

In Settings → General, you can toggle interface sounds, set their volume, and click Test. Glass clicks are used for switches. The LCD uses soft left and right clicks to move between screens. Large buttons and menus use a selection click. Knobs use a synthesized detent. Clicks fire when crossing one of 20 range steps. Sliders play short pops whose pitch and panning follow their position, with a minimum 40 ms interval between effects. Sound effects play through the current Windows default output. If a running mixer captures that device through Loopback, interface sounds are temporarily disabled to keep them out of the captured stream.

Interface sound effects come from Kenney Interface Sounds, licensed under CC0 1.0. The license is in `assets/ui-sounds/LICENSE.txt`. Source: https://kenney.nl/assets/interface-sounds

## LCD games and animations

The system tray has independent RUST MIX and RUSTVBN tabs for choosing which mixer controls the master and channels. Tray tab selection does not change the open app screen. The tray exposes the master and channels 1–4 for both mixers.

Use the left mouse button to move forward through LCD screens and the right button to move back. The waveform oscilloscope and segmented level display were removed. Games and animations include Flappy (Space, W, or Up), Snake (arrows or WASD), a bouncing DVD logo, a cat that moves, rests, and grooms, and a pixel runner (W starts and jumps; S or Down speeds up descent). The LCD log shows events from Rust Mix using Windows local time, not the Windows system log.
