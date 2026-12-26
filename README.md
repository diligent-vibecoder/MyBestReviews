# MyBestReviews

[![CI](https://github.com/diligent-vibecoder/MyBestReviews/actions/workflows/ci.yml/badge.svg)](https://github.com/diligent-vibecoder/MyBestReviews/actions/workflows/ci.yml)
[![Release](https://github.com/diligent-vibecoder/MyBestReviews/actions/workflows/release.yml/badge.svg)](https://github.com/diligent-vibecoder/MyBestReviews/actions/workflows/release.yml)
[![License: CC0-1.0](https://img.shields.io/badge/License-CC0_1.0-lightgrey.svg)](LICENSE)

A lightweight **Tauri v2 + Rust + SQLite** desktop app enabling small shop, café, and restaurant owners to display authentic **Google Maps** and **Tripadvisor** customer reviews and overall scores on a single printable poster or digital display screen (vector **PDF & SVG**)—with **zero scrolling** and **zero review editing**.

## Key Features

- **Separate Google Maps & Tripadvisor Workspaces**: Authentic light-mode themes matching Google Maps (blue + gold stars) and Tripadvisor (emerald green + rating bubbles).
- **100% Verbatim & Uneditable Reviews**: Customer comments, ratings, and timestamps cannot be altered. Appended `(Translated by Google)` blocks are cleanly separated so reviews stay in their original language by default (with an optional attributed toggle).
- **Offline Filtering + Optional AI Ranking**: Instant local language detection, rating, and date filters—plus optional cached OpenRouter (`typesafe/jev-1.14`) quality ranking (**Best Written Overall**, **Short & Punchy**, **Detailed Stories**).
- **Multiple Saved Selection Tabs**: Keep separate review boards per platform or language (e.g., *Main Window (English)*, *Vetrina Italiano*, *16:9 Screen*), with **Auto-Fit 1 Page** or manual font sizing and overflow protection.
- **Main Poster + Counter QR Card**: Toggle the *"Leave us a review"* QR code on or off the main sheet while always generating a separate printable counter QR card (vector PDF & SVG).
- **Demo Mode + Built-in Owner Guide (`?`)**: Ships with watermarked multi-language demo reviews and step-by-step instructions for loading real reviews.

## Download & Install

Prebuilt installers for **Windows** (`.msi`, `.exe`), **macOS** (`.dmg` for Apple Silicon & Intel), and **Linux** (`.AppImage`, `.deb`, `.rpm`) are published on the [**Releases**](https://github.com/diligent-vibecoder/MyBestReviews/releases) page.

> **Note:** Installers are currently unsigned. See [**docs/USAGE.md**](docs/USAGE.md#installing-unsigned-builds) for quick instructions on opening unsigned builds on macOS and Windows.

## Documentation

- [**Usage & Setup Guide (`docs/USAGE.md`)**](docs/USAGE.md) — Installing unsigned builds, importing Google Maps / Tripadvisor reviews, optional OpenRouter AI setup, and exporting posters.
- [**Building & Releasing (`docs/BUILDING.md`)**](docs/BUILDING.md) — Local development prerequisites, running tests, building installers, cutting GitHub Releases, and optional encrypted activation codes.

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
