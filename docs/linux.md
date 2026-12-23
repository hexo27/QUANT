# QUANT on Linux

The Linux build shares the tool catalog (`ui/*.json`), icons, conversion
engine, library and duplicate finder with the Windows application. It has its
own native egui front-end in `src/linux_app.rs`; the original Windows
application stays in `src/win.rs` and is compiled only on Windows.

**75 of the 99 tools work on Linux today.** The other 24 stay listed in the
catalog with their description and are marked **Windows** so both builds show
the same tools.

## Build

Requirements:

- stable Rust (edition 2024, Rust 1.85 or newer) with `cargo`
- a working X11 or Wayland session with OpenGL/EGL and `libxkbcommon`
  (standard `winit`/`glow` requirements; on Debian/Ubuntu:
  `libxkbcommon-dev libgl1-mesa-dev libegl1-mesa-dev libwayland-dev libx11-dev`)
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
| `node` | JS runtime for yt-dlp and helper scripts | distro package or `tools/node` |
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

## Available tools (75)

| Kind | Count | Tools |
| --- | --- | --- |
| File conversions and media tools | 36 | Mega Converter, Video frame, Audio volume, Rotate image, Video to GIF, Mute video, Remove background, Convert image, Compress video, Extract audio, Resize image, Video speed, Frame rate, Video size, Rotate video, Video crop, Loop video, Convert to MP4, Normalize audio, Reduce noise, Mono audio, Audio speed, Bass boost, Fade in, Shorten pauses, Crop image, Photo filters, Blur image, JPEG compression, Pixelate, Sharpen, Round avatar, White border, Fit, Voice Split, Reframe |
| Online media | 16 | YouTube, TikTok, Twitch, Kick, Instagram, Streamable, Dailymotion and X (Twitter) → MP4 / MP3 |
| Text and developer tools | 15 | Word count, Letter case, Clean lines, JSON formatter, Base64, URL encoding, Password maker, UUID generator, Color picker, Unix time, Data size, Percentages, Stopwatch, Countdown, Random picker |
| Photos and colour | 7 | Color Finder, Photo palette, Image info, Color contrast, Color shades, Gradient maker, Create QR code |
| Files | 1 | Duplicate (identical files and similar photos) |

The library page lists results from the output folder and can open or move
them to the freedesktop trash.

## Windows-only tools (24)

| Area | Tools |
| --- | --- |
| Recording & screen | Recording, Clipping, Screenshot |
| Display | Display colour |
| Audio | App mixer, Microphone, Record Voice, AI Voice Changer |
| Phone & sharing | Phone transfer, File link, Virtual Microphone, Virtual Camera, Remote Touchpad, Universal Clipboard, Virtual Display, Wi-Fi Speaker |
| Screen reading | Live OCR, Live Translator |
| Files & automation | Auto Sorter, Disk map, Uninstaller, Restore, Limiter, Auto clicker |

These depend on Windows APIs (Windows Graphics Capture, Media Foundation,
WASAPI, Windows OCR, registry, Win32 input injection). They are planned as
separate Linux back-ends:

- screen capture: PipeWire/XDG Desktop Portal + FFmpeg or GStreamer
- audio: PipeWire or PulseAudio mixing and capture
- OCR/translation: Tesseract (or a similar local engine) and the existing
  translation helper scripts
- phone bridge: `ui/bridge.cjs` is mostly portable; the Rust side needs a
  Linux friendly listener/TLS pairing flow
- file tools: sorter and disk map without Windows file attributes or registry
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

## Source layout changes

| Path | Role |
| --- | --- |
| `src/main.rs` | Small cross-platform entry point, picks `win` or `linux_app` |
| `src/win.rs` | Unchanged Windows application module tree (compiled with `cfg(windows)`) |
| `src/linux_app.rs` | Linux egui front-end, CLI helpers and UI tests |
| `src/lib.rs` and its modules | Shared engine (`engine.rs`, `extras.rs`, `mega.rs`, `pictures.rs`, `split.rs`, `workshop.rs`, `system.rs`) |
| `src/system.rs` | Platform modules: Windows Registry/Shell APIs, Linux freedesktop implementations |
| `build.rs` | C++/WinRT capture and Windows libraries are compiled only on Windows |
| `Cargo.toml` | Windows-only dependencies moved to `target.'cfg(windows)'`; Linux windowing/portal features enabled |

The Windows application keeps its original module tree, commands and behavior:
`cargo check --all-targets`, `sestavit.ps1` and the existing Windows tests
still apply on Windows.
