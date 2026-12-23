# QUANT on Linux

The Linux build shares the tool catalog (`ui/*.json`), icons, conversion
engine, library and duplicate finder with the Windows application. It has its
own native egui front-end in `src/linux_app.rs`; the original Windows
application stays in `src/win.rs` and is compiled only on Windows.

**85 of the 99 tools work on Linux today.** The other 14 stay listed in the
catalog with their description and are marked **Windows** so both builds show
the same tools.

## Build

Requirements:

- stable Rust (edition 2024, Rust 1.85 or newer) with `cargo`
- a working X11 or Wayland session with OpenGL/EGL and `libxkbcommon`
  (standard `winit`/`glow` requirements; on Debian/Ubuntu:
  `libxkbcommon-dev libgl1-mesa-dev libegl1-mesa-dev libwayland-dev libx11-dev`)
- ALSA development headers for microphone recording:
  `libasound2-dev pkg-config` (the audio device is opened through ALSA; on
  PipeWire or PulseAudio systems the default ALSA `pulse`/`pipewire` device
  forwards to the running sound server)
- runtime tools, see below

```sh
cargo build --release --bin QUANT
./target/release/QUANT
```

`cargo test` runs the library tests and the Linux UI tests:

```sh
cargo test --lib
cargo test --bin QUANT
```

## Runtime tools

The engine looks for tools in the `tools` folder next to the executable (or in
the repository `tools` folder when running from `target/`) and falls back to
programs on `PATH`. The Windows `.exe` names from the catalog map to Linux
names automatically.

| Tool | Used for | How to provide it |
| --- | --- | --- |
| `ffmpeg`, `ffprobe` | video/audio conversion, thumbnails | distro package (e.g. `ffmpeg`) or copy into `tools/` |
| `yt-dlp` | online media downloads | distro package or `tools/yt-dlp` |
| `node` | JS runtime for yt-dlp, File link relay uploads, Virtual Camera/Universal Clipboard and helper scripts | distro package or `tools/node` |
| `photorec` | Restore (deleted file recovery) | distro package `testdisk` (provides `photorec`), or copy it into `tools/photorec`; raw device access is requested through `pkexec` |
| `tesseract` | Live OCR and Live Translator OCR | distro package `tesseract` plus language data (e.g. `tesseract-data-eng`, `tesseract-data-ces` on Arch; `tesseract-ocr`, `tesseract-ocr-eng`, `tesseract-ocr-ces` on Debian/Ubuntu), or `tools/tesseract` |
| `libonnxruntime.so` | Remove background, Voice Split | official [ONNX Runtime](https://github.com/microsoft/onnxruntime/releases) Linux x64 build (1.20.1 tested), copy to `tools/libonnxruntime.so` |
| `u2netp.onnx` | Remove background | from the QUANT release archive or the [rembg](https://github.com/danielgatis/rembg/releases) `u2netp.onnx`, copy to `tools/u2netp.onnx` |

`tools/*` binaries and models are ignored by git (only the license texts are
tracked), matching the Windows layout. Voice Split downloads its Spleeter
models on first use into `~/.cache/QUANT/Models` and verifies their SHA-256.

Check the setup without opening a window:

```sh
./target/release/QUANT --check-package
```

## Command line

| Flag | Description |
| --- | --- |
| `--list-tools` | List all catalog entries with their Linux support status |
| `--run <tool> <source> [option]` | Run a tool from the shell and print result paths |
| `--check-package` | Verify catalogs and runtime tools (exit code 2 when incomplete) |
| `--version`, `--help` | Version / usage |

Examples:

```sh
QUANT --run resize photo.png 160
QUANT --run ytvideo "https://youtu.be/…" 720
QUANT --run case "hello" ABC
QUANT --run duplicate ~/Pictures
```

Results are saved to the output folder (`~/QUANT` by default), sorted into the
same `Videos`, `Images`, `Audio`, … subfolders as on Windows.

## Available tools (85)

| Kind | Count | Tools |
| --- | --- | --- |
| File conversions and media tools | 36 | Mega Converter, Video frame, Audio volume, Rotate image, Video to GIF, Mute video, Remove background, Convert image, Compress video, Extract audio, Resize image, Video speed, Frame rate, Video size, Rotate video, Video crop, Loop video, Convert to MP4, Normalize audio, Reduce noise, Mono audio, Audio speed, Bass boost, Fade in, Shorten pauses, Crop image, Photo filters, Blur image, JPEG compression, Pixelate, Sharpen, Round avatar, White border, Fit, Voice Split, Reframe |
| Online media | 16 | YouTube, TikTok, Twitch, Kick, Instagram, Streamable, Dailymotion and X (Twitter) → MP4 / MP3 |
| Text and developer tools | 17 | Word count, Letter case, Clean lines, JSON formatter, Base64, URL encoding, Password maker, UUID generator, Color picker, Unix time, Data size, Percentages, Stopwatch, Countdown, Random picker, Live OCR, Live Translator |
| Photos and colour | 7 | Color Finder, Photo palette, Image info, Color contrast, Color shades, Gradient maker, Create QR code |
| Files | 4 | Duplicate (identical files and similar photos), Auto Sorter, Disk map, Restore |
| Phone & sharing | 4 | Phone transfer, File link, Virtual Camera, Universal Clipboard |
| Audio recording | 1 | Record Voice |

The library page lists results from the output folder and can open or move
them to the freedesktop trash.

### Notes on the Linux implementations

- **Phone transfer** runs the same LAN HTTP server and QR page (`ui/phone.html`)
  as Windows on a fixed TCP port **27843**, with local IP detection through
  `if-addrs`, upload/download, notes and expiry. **TCP port 27843 must be open
  in the host firewall** (for example `sudo ufw allow 27843/tcp`); if another
  process already occupies the port, sharing cannot start.
- **File link** uploads to the same Node relay as Windows (`ui/send.cjs`) and
  needs `node` on `PATH` or in `tools/`.
- **Virtual Camera** and **Universal Clipboard** run the same local HTTPS
  bridge as Windows (`ui/bridge.cjs`) through `node`, with QR pairing and a
  desktop approval. Virtual Camera receives the phone camera as JPEG frames and
  exposes a local OBS Browser Source URL; Universal Clipboard syncs clipboard
  text both ways with the desktop clipboard. The bridge listens on a private
  LAN address on an ephemeral HTTPS port (or port **47658** when "Reuse link"
  is enabled), so allow that port in your firewall if one is active. A custom
  TLS pair can be placed in `$XDG_CONFIG_HOME/QUANT/mobile-cert.pem` and
  `mobile-key.pem`; otherwise a temporary certificate is generated per session.
- **Restore** lists block devices from `/sys/class/block` and `/proc/mounts`,
  refuses a destination on the same mounted filesystem as the source, and
  launches `photorec` through `pkexec` (or directly when already root).
  Results are written to `recup_dir.*` in the selected destination folder.
- **Live OCR** and **Live Translator** share Screen/Image region capture and
  OCR. Screen capture uses the freedesktop
  `org.freedesktop.portal.Screenshot` portal (non-interactive full-screen
  capture; requires a running `xdg-desktop-portal`) and OCR uses `tesseract`
  with an OCR language selector (Auto uses installed Czech/English packs).
  Live OCR copies extracted text/changes to the clipboard and can save the
  selected crop as PNG. Live Translator adds Reply and Screen modes with the
  same language pairs, optional response pairing, and Google consent flow as
  Windows; translation uses the bundled Node helper `ui/translate.cjs`.
  Images stay on the PC; only recognized text is sent to Google after consent.
  Live mode refreshes the selected region roughly every 650 ms and shows the
  translated text in QUANT (there is no floating overlay above other windows
  yet).
- **Record Voice** captures through ALSA/`cpal` with the same DSP chain as
  Windows (gain, low-cut, RNNoise noise suppression, leveler, limiter, 5-second
  auto-tune) and writes 48 kHz WAV files. No external recorder or `ffmpeg`
  invocation is used.
- **Auto Sorter** stores rules and per-profile settings in the shared
  preferences file and keeps its undo history in
  `$XDG_CONFIG_HOME/QUANT/sorter-history.json`. It reads the XDG user folders
  (`Desktop`, `Downloads`, …) and compares files by device/inode/mtime.
- **Disk map** scans without following symlinks and moves to the freedesktop
  trash while protecting system directories and the home/config/executable
  ancestors. The root chooser shows mounted filesystems with free-space bars
  from `statvfs`.

## Windows-only tools (14)

| Area | Tools |
| --- | --- |
| Recording & screen | Recording, Clipping, Screenshot |
| Display | Display colour |
| Audio | App mixer, Microphone, AI Voice Changer |
| Phone & sharing | Virtual Microphone, Remote Touchpad, Virtual Display, Wi-Fi Speaker |
| Files & automation | Uninstaller, Limiter, Auto clicker |

These depend on Windows APIs (Windows Graphics Capture, Media Foundation,
WASAPI mixing, registry, Win32 input injection, virtual drivers).
They are planned as separate Linux back-ends:

- screen capture: PipeWire/XDG Desktop Portal + FFmpeg or GStreamer
- audio mixing and virtual devices: PipeWire or PulseAudio mixing and capture
- phone bridge: `ui/bridge.cjs` already powers Virtual Camera and Universal
  Clipboard; the remaining phone tools need audio loopback (Virtual Microphone,
  Wi-Fi Speaker), input injection (Remote Touchpad) and screen capture (Virtual
  Display)
- Windows system tools: uninstaller, limiter and auto clicker need Linux
  equivalents (desktop entries/packages, XDG portals, uinput/evdev)
- tray icon and global shortcuts via StatusNotifierItem / XDG portals

## Linux integration

- Preferences: `$XDG_CONFIG_HOME/QUANT/preferences.json` (default
  `~/.config/QUANT`), compatible JSON layout with per-tool options and
  favourites.
- Cache: `$XDG_CACHE_HOME/QUANT` (default `~/.cache/QUANT`) for thumbnails and
  ONNX models.
- Output folder: `~/QUANT` by default, editable in Settings.
- Trash uses the freedesktop.org home trash specification
  (`~/.local/share/Trash/files` + `info/*.trashinfo`), including a copy
  fallback when the source is on another filesystem.
- Opening files/folders uses `xdg-open`; copying a file path puts a `file://`
  URI on the clipboard.
- Autostart uses `~/.config/autostart/QUANT.desktop`.
- Auto Sorter history: `$XDG_CONFIG_HOME/QUANT/sorter-history.json`.
- Microphone capture uses ALSA via `cpal`; audio devices are listed from the
  ALSA/PipeWire/PulseAudio plugins and the selected device id is stored in
  preferences.
- Phone transfer listens on fixed TCP port `27843` (open it in the firewall);
  File link, Virtual Camera and Universal Clipboard invoke `node` from `tools/`
  or `PATH`.
- Virtual Camera/Universal Clipboard certificates: `$XDG_CONFIG_HOME/QUANT/mobile-cert.pem`
  and `mobile-key.pem` (optional; temporary certificate generated otherwise).
- Restore uses `photorec` from `testdisk` and `pkexec`; recovered files are
  written to the chosen destination folder's `recup_dir.*`.
- Live OCR and Live Translator use the desktop Screenshot portal
  (`xdg-desktop-portal`), `tesseract` with installed language packs, and `node`
  for translation.

## Source layout changes

| Path | Role |
| --- | --- |
| `src/main.rs` | Small cross-platform entry point, picks `win` or `linux_app` |
| `src/win.rs` | Unchanged Windows application module tree (compiled with `cfg(windows)`) |
| `src/linux_app.rs` | Linux egui front-end, CLI helpers and UI tests |
| `src/linux/*.rs` | Linux-only tool modules (phone, share, connect, restore, vision, narration, sorter, disk) included by `linux_app.rs` |
| `src/lib.rs` and its modules | Shared engine (`engine.rs`, `extras.rs`, `mega.rs`, `pictures.rs`, `split.rs`, `workshop.rs`, `system.rs`) |
| `src/system.rs` | Platform modules: Windows Registry/Shell APIs, Linux freedesktop implementations |
| `build.rs` | C++/WinRT capture and Windows libraries are compiled only on Windows |
| `Cargo.toml` | Windows-only dependencies moved to `target.'cfg(windows)'`; Linux windowing/portal features enabled; non-Windows `cpal`/`libc` for audio capture and filesystem stats, `zbus` for the desktop screenshot portal; shared `rcgen` for the mobile bridge |

The Windows application keeps its original module tree, commands and behavior:
`cargo check --all-targets`, `sestavit.ps1` and the existing Windows tests
still apply on Windows.
