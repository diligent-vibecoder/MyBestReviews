# MyBestReviews

[![Download Desktop App](https://img.shields.io/github/v/release/diligent-vibecoder/MyBestReviews?include_prereleases&label=Download%20Desktop%20App&style=for-the-badge&logo=github&color=2ea44f)](https://github.com/diligent-vibecoder/MyBestReviews/releases/latest)
[![Read Documentation (EN)](https://img.shields.io/badge/Docs%20(EN)-GitHub%20Pages-2563eb?style=for-the-badge&logo=readthedocs&logoColor=white)](https://diligent-vibecoder.github.io/MyBestReviews/)
[![Leggi Documentazione (IT)](https://img.shields.io/badge/Docs%20(IT)-Italiano-0284c7?style=for-the-badge&logo=readthedocs&logoColor=white)](https://diligent-vibecoder.github.io/MyBestReviews/it/)

[![CI](https://github.com/diligent-vibecoder/MyBestReviews/actions/workflows/ci.yml/badge.svg)](https://github.com/diligent-vibecoder/MyBestReviews/actions/workflows/ci.yml)
[![Docs Deployment](https://github.com/diligent-vibecoder/MyBestReviews/actions/workflows/docs.yml/badge.svg)](https://github.com/diligent-vibecoder/MyBestReviews/actions/workflows/docs.yml)
[![Build & Publish Release](https://github.com/diligent-vibecoder/MyBestReviews/actions/workflows/release.yml/badge.svg)](https://github.com/diligent-vibecoder/MyBestReviews/actions/workflows/release.yml)
[![License: CC0-1.0](https://img.shields.io/badge/License-CC0_1.0-lightgrey.svg)](LICENSE)
[![Platforms](https://img.shields.io/badge/platforms-Windows%20%7C%20macOS%20%7C%20Linux-blue.svg)](#download-desktop-app)

**Language / Lingua:** **English** · [**Leggi questo README in Italiano →**](README.it.md) · [**Documentation (EN)**](https://diligent-vibecoder.github.io/MyBestReviews/) · [**Documentazione (IT)**](https://diligent-vibecoder.github.io/MyBestReviews/it/)

A lightweight **Tauri v2 + Rust + SQLite** desktop app enabling small shop, café, and restaurant owners to display authentic **Google Maps** and **Tripadvisor** customer reviews and overall scores on a single printable poster or digital display screen (vector **PDF & SVG**)—with **zero scrolling** and **zero review editing**.

---

## Download Desktop App

Grab the pre-built installer for your platform below, or browse [**All Releases →**](https://github.com/diligent-vibecoder/MyBestReviews/releases/latest).

| Operating System | Primary Installer (1-Click Download) | Alternative Formats |
| :--- | :--- | :--- |
| **Windows** (x64) | [**⬇ Download `.exe` Setup**](https://github.com/diligent-vibecoder/MyBestReviews/releases/latest/download/MyBestReviews_Windows_x64-setup.exe) | [`.msi` Installer](https://github.com/diligent-vibecoder/MyBestReviews/releases/latest/download/MyBestReviews_Windows_x64.msi) |
| **macOS** (Apple Silicon M1–M4) | [**⬇ Download `.dmg` (Apple Silicon)**](https://github.com/diligent-vibecoder/MyBestReviews/releases/latest/download/MyBestReviews_macOS_AppleSilicon.dmg) | — |
| **macOS** (Intel x64) | [**⬇ Download `.dmg` (Intel x64)**](https://github.com/diligent-vibecoder/MyBestReviews/releases/latest/download/MyBestReviews_macOS_Intel.dmg) | — |
| **Linux** (x86_64) | [**⬇ Download `.deb` (Ubuntu / Debian)**](https://github.com/diligent-vibecoder/MyBestReviews/releases/latest/download/MyBestReviews_Linux_amd64.deb) | [`.AppImage` (Universal)](https://github.com/diligent-vibecoder/MyBestReviews/releases/latest/download/MyBestReviews_Linux_amd64.AppImage) · [`.rpm` (Fedora / RHEL)](https://github.com/diligent-vibecoder/MyBestReviews/releases/latest/download/MyBestReviews_Linux_x86_64.rpm) |

> [!NOTE]
> **Unsigned Installers:** Pre-built installers are currently unsigned. On **macOS**, run `xattr -cr /Applications/MyBestReviews.app` if Gatekeeper blocks first launch; on **Windows**, click **More info → Run anyway** in SmartScreen. See [**Installation & First Launch**](https://diligent-vibecoder.github.io/MyBestReviews/installation/) for full instructions.

---

## Key Features

- **Separate Google Maps & Tripadvisor Workspaces**: Authentic light-mode themes matching Google Maps (blue + gold stars) and Tripadvisor (emerald green + rating bubbles).
- **100% Verbatim & Uneditable Reviews**: Customer comments, ratings, and timestamps cannot be altered. Appended `(Translated by Google)` blocks are cleanly separated so reviews stay in their original language by default (with an optional attributed toggle).
- **Bilingual Interface (English / Italian)**: Quick **EN / IT** switcher in the header (auto-detecting your system language on first launch), independent from the printable poster's label language.
- **Offline Filtering + Optional AI Ranking**: Instant local language detection, rating, and date filters—plus optional cached OpenRouter (`typesafe/jev-1.14`) quality ranking (**Best Written Overall**, **Short & Punchy**, **Detailed Stories**).
- **Multiple Saved Selection Tabs**: Keep separate review boards per platform or language (e.g., *Main Window (English)*, *Vetrina Italiano*, *16:9 Screen*), with **Auto-Fit 1 Page** or manual font sizing and overflow protection.
- **Main Poster + Counter QR Card**: Toggle the *"Leave us a review"* QR code on or off the main sheet while always generating a separate printable counter QR card (vector PDF & SVG).
- **Demo Mode + Built-in Owner Guide (`?`)**: Ships with watermarked multi-language demo reviews and step-by-step instructions for loading real reviews.

## Documentation

Browse the full bilingual documentation site on GitHub Pages (**[English](https://diligent-vibecoder.github.io/MyBestReviews/)** · **[Italiano](https://diligent-vibecoder.github.io/MyBestReviews/it/)**):

- [**Installation & First Launch**](https://diligent-vibecoder.github.io/MyBestReviews/installation/) — Pre-built installers, unsigned build instructions, local data directory, and building from source.
- [**Importing Real Reviews**](https://diligent-vibecoder.github.io/MyBestReviews/importing-reviews/) — Google Takeout `.zip`, Google Business Profile OAuth 2.0, Tripadvisor Content API, and read-only JSON/CSV archives.
- [**Posters, Tabs & Exports**](https://diligent-vibecoder.github.io/MyBestReviews/posters-and-exports/) — Offline filtering, saved selection tabs, templates, Auto-Fit 1 Page, QR cards, and vector PDF/SVG exports.
- [**Optional AI Ranking & Releases**](https://diligent-vibecoder.github.io/MyBestReviews/ai-ranking-and-building/) — OpenRouter `typesafe/jev-1.14` ranking, Query Tester, encrypted family activation codes, and automated GitHub Releases.

## Quick Start (Development)

```bash
# Run Rust unit & integration tests
cargo test --manifest-path src-tauri/Cargo.toml

# Launch the Tauri v2 desktop app
cargo run --manifest-path src-tauri/Cargo.toml

# Or run a local HTTP preview server on http://127.0.0.1:8788
cargo run --manifest-path src-tauri/Cargo.toml -- serve --port 8788
```

## License

Dedicated to the public domain under [**CC0 1.0 Universal**](LICENSE).
