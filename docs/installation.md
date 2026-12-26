# Installation & First Launch

## Download Desktop App

Grab the pre-built installer for your platform from [GitHub Releases](https://github.com/diligent-vibecoder/MyBestReviews/releases/latest):

| Operating System | Primary Installer (1-Click Download) | Alternative Formats |
| :--- | :--- | :--- |
| **Windows** (x64) | [**Download `.exe` Setup**](https://github.com/diligent-vibecoder/MyBestReviews/releases/latest/download/MyBestReviews_Windows_x64-setup.exe) | [`.msi` Installer](https://github.com/diligent-vibecoder/MyBestReviews/releases/latest/download/MyBestReviews_Windows_x64.msi) |
| **macOS** (Apple Silicon M1–M4) | [**Download `.dmg` (Apple Silicon)**](https://github.com/diligent-vibecoder/MyBestReviews/releases/latest/download/MyBestReviews_macOS_AppleSilicon.dmg) | — |
| **macOS** (Intel x64) | [**Download `.dmg` (Intel x64)**](https://github.com/diligent-vibecoder/MyBestReviews/releases/latest/download/MyBestReviews_macOS_Intel.dmg) | — |
| **Linux** (x86_64) | [**Download `.deb` (Ubuntu / Debian)**](https://github.com/diligent-vibecoder/MyBestReviews/releases/latest/download/MyBestReviews_Linux_amd64.deb) | [`.AppImage` (Universal)](https://github.com/diligent-vibecoder/MyBestReviews/releases/latest/download/MyBestReviews_Linux_amd64.AppImage) · [`.rpm` (Fedora / RHEL)](https://github.com/diligent-vibecoder/MyBestReviews/releases/latest/download/MyBestReviews_Linux_x86_64.rpm) |

---

## Installing Unsigned Builds

!!! warning "Unsigned Pre-Built Installers"
    Pre-built installers on GitHub Releases are currently unsigned. Your operating system may show a one-time security warning on first launch.

=== "Windows"

    1. Download `MyBestReviews_Windows_x64-setup.exe` (or `.msi`) and double-click it.
    2. If **Windows Defender SmartScreen** says *"Windows protected your PC"*, click **More info** → **Run anyway**.
    3. Follow the installer wizard and launch **MyBestReviews** from the Start Menu.

=== "macOS"

    1. Download the `.dmg` matching your Mac:
       - **Apple Silicon** (`M1` / `M2` / `M3` / `M4`)
       - **Intel x64**
    2. Open the `.dmg` and drag **MyBestReviews** into **Applications**.
    3. If macOS says the app is *"damaged"* or *"cannot be opened because the developer cannot be verified"*, remove the quarantine flag once in **Terminal**:
       ```bash
       xattr -cr /Applications/MyBestReviews.app
       ```
    4. Launch **MyBestReviews** normally from **Applications**.

=== "Linux"

    - **Debian / Ubuntu (`.deb`)**:
      ```bash
      sudo apt install ./MyBestReviews_Linux_amd64.deb
      ```
    - **Universal AppImage (`.AppImage`)**:
      ```bash
      chmod +x MyBestReviews_Linux_amd64.AppImage
      ./MyBestReviews_Linux_amd64.AppImage
      ```
    - **Fedora / RHEL (`.rpm`)**:
      ```bash
      sudo dnf install ./MyBestReviews_Linux_x86_64.rpm
      ```

---

## First Launch & Interface Language

On first launch, MyBestReviews automatically detects your system language (selecting **Italiano** if your OS/browser is set to Italian, or **English** otherwise) and opens in **Demo Mode** with sample multi-language reviews.

- Click **`EN`** or **`IT`** in the top-right header at any time to switch the interface language immediately.
- Click the **`?`** button or the **DEMO MODE** badge in the top bar to open the built-in owner setup guide and load your real store reviews.

---

## Local Data Directory

By default, MyBestReviews stores its local SQLite database (`mybestreviews.db`), exported PDFs/SVGs (`exports/`), and local settings in:

```text
~/MyBestReviews
```

You can override the data directory when launching from the command line:

```bash
mybestreviews --data-dir /path/to/custom-folder
```

---

## Building from Source

### Prerequisites

- **Rust** (stable toolchain via [rustup](https://rustup.rs/))
- **Node.js** (LTS, used only for the `@tauri-apps/cli` bundler)
- Standard [Tauri v2 system prerequisites](https://v2.tauri.app/start/prerequisites/):
  - **Linux (Ubuntu / Debian)**:
    ```bash
    sudo apt-get update
    sudo apt-get install -y \
      libwebkit2gtk-4.1-dev \
      build-essential \
      curl \
      wget \
      file \
      libxdo-dev \
      libssl-dev \
      libayatana-appindicator3-dev \
      librsvg2-dev \
      patchelf \
      rpm
    ```
  - **macOS**: Xcode Command Line Tools (`xcode-select --install`)
  - **Windows**: Microsoft C++ Build Tools & WebView2 (preinstalled on Windows 10/11)

### Run & Build Commands

```bash
# Install Tauri CLI
npm install

# Run Rust unit & integration tests
cargo test --manifest-path src-tauri/Cargo.toml

# Launch the desktop app in dev mode
cargo run --manifest-path src-tauri/Cargo.toml

# Or run a standalone local HTTP preview server (no native window)
cargo run --manifest-path src-tauri/Cargo.toml -- serve --port 8788

# Build native installers (output in src-tauri/target/release/bundle/)
npm run build
```
