# ImageViewer

Fast, lightweight image and video viewer and quick editor for Windows, built with Rust and `egui`.

## Features

- **Wide format support**: Standard images (`JPG`, `PNG`, `WebP`, `BMP`, `TIFF`, `TGA`, `ICO`, `QOI`, `HDR`, `EXR`), animated `GIF`/`WebP`, vector `SVG`/`SVGZ`, extended/RAW formats (`HEIC`, `AVIF`, `JXL`, `PSD`, `CR2`/`CR3`/`NEF`/`ARW`/`DNG`, etc. via ImageMagick/FFmpeg), and video playback (via FFmpeg).
- **Gallery & preloading**: Thumbnail grid with search, sorting, and multi-threaded background decoding.
- **Quick editor**: Rotate, flip, crop with aspect ratios, resize with resampling filters, undo stack, overwrite or save copy.
- **Metadata inspector**: Searchable EXIF & file metadata panel with GPS Google Maps link.
- **Windows integration**: User-level installer & file association manager (`--setup`, `--associate`, `--uninstall`).
- **Multi-language**: English (default), Español, Português, Français, Deutsch, Italiano — switchable from the top-right `🌐` menu (persisted in `HKCU\Software\ImageViewer`).

## Download & Install

Download the latest release from [GitHub Releases](https://github.com/apopovsky/ImageViewer/releases/latest):

- **Installer (recommended)**: `ImageViewer-Setup-<version>.exe` — fast, user-level Windows installer (no admin rights required). Installs to `%LOCALAPPDATA%\Programs\ImageViewer`, adds Start Menu / optional Desktop shortcuts, registers in Add/Remove Programs, and opens the file association manager.
- **Portable**: `ImageViewer.exe` — standalone single-file executable, no installation required.

## Build & Run

Requires [Rust](https://www.rust-lang.org/tools/install) (and optionally `ffmpeg`/`ffprobe` and ImageMagick `magick` in `PATH` for video and RAW/HEIC/AVIF decoding).

```bash
cargo build --release
```

The binary will be at `target/release/ImageViewer.exe`.

- Build the Windows installer locally (requires [Inno Setup 6](https://jrsoftware.org/isinfo.php)): `.\scripts\build-installer.ps1`
- Launch built-in installer / file associations: `ImageViewer.exe --setup` (or `Instalar-ImageViewer.bat`)
- Optional CLI language override: `ImageViewer.exe --lang en` (`en`, `es`, `pt`, `fr`, `de`, `it`)

## Shortcuts

- `Ctrl+O` / `Ctrl+Shift+O`: Open file / folder
- `Left` / `Right` / Mouse wheel: Previous / next item
- `Enter` / `Esc`: Toggle Gallery / Single view
- `Ctrl+Wheel` / `+` / `-` / `0` / `1`: Zoom, Fit, 100%
- `Space`: Play / pause video or animation
- `C` / `Ctrl+E` / `Ctrl+L` / `Ctrl+R` / `Ctrl+Z` / `Ctrl+S`: Crop, resize, rotate, undo, save
- `I` / `F` / `T` / `F11` / `Del`: Info panel, bottom filmstrip, transparency grid, fullscreen, Recycle Bin

## Support

If you find this project useful, consider buying me a coffee!

[![Ko-fi](https://img.shields.io/badge/Ko--fi-Support%20me-FF5E5B?style=for-the-badge&logo=ko-fi&logoColor=white)](https://ko-fi.com/apopovsky)
[![Cafecito](https://img.shields.io/badge/Cafecito-Argentina-00A8E8?style=for-the-badge&logo=buymeacoffee&logoColor=white)](https://cafecito.app/apopovsky)
