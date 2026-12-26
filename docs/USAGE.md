# Usage & Setup Guide

## Installing Unsigned Builds

Prebuilt installers on the [GitHub Releases](https://github.com/diligent-vibecoder/MyBestReviews/releases) page are currently unsigned. Your operating system may show a security prompt on first launch:

### Windows (`.msi` or `-setup.exe`)
1. Download the `.msi` or `-setup.exe` installer and double-click it.
2. If **Windows Defender SmartScreen** says *"Windows protected your PC"*, click **More info** → **Run anyway**.

### macOS (`.dmg`)
1. Download the `.dmg` matching your Mac:
   - **`aarch64`** for Apple Silicon (M1 / M2 / M3 / M4)
   - **`x64`** for Intel Macs
2. Open the `.dmg` and drag **MyBestReviews** into **Applications**.
3. If macOS says the app is *"damaged"* or *"cannot be opened because the developer cannot be verified"*, remove the quarantine attribute once in Terminal:
   ```bash
   xattr -cr /Applications/MyBestReviews.app
   ```
   Then open **MyBestReviews** normally from Applications.

### Linux (`.AppImage`, `.deb`, `.rpm`)
- **AppImage**:
  ```bash
  chmod +x MyBestReviews_*.AppImage
  ./MyBestReviews_*.AppImage
  ```
- **Debian / Ubuntu (`.deb`)**:
  ```bash
  sudo apt install ./MyBestReviews_*.deb
  ```
- **Fedora / RHEL (`.rpm`)**:
  ```bash
  sudo dnf install ./MyBestReviews-*.rpm
  ```

---

## Exiting Demo Mode & Loading Real Reviews

MyBestReviews opens in **Demo Mode** with watermarked multi-language sample reviews so you can explore the layout right away. Click the **`?`** button or **DEMO MODE** badge in the top bar for step-by-step owner instructions.

Supported import methods:
- **Google Maps**:
  - **Google Takeout** `.zip` or `reviews.json` (offline, no API approval required)
  - **Google Business Profile OAuth 2.0 API**
  - **Read-only JSON / CSV archive**
- **Tripadvisor**:
  - **Tripadvisor Content API**
  - **Read-only JSON / CSV archive**

All imported reviews are stored verbatim in a local SQLite database and cannot be edited. Appended `(Translated by Google)` blocks are separated automatically so reviews display in their original language by default.

---

## Curating & Exporting Posters

1. **Switch Workspace**: Choose **Google Maps** or **Tripadvisor** in the top bar.
2. **Filter Offline**: Filter by auto-detected language, minimum rating, and date range—no internet connection or API key required.
3. **Optional AI Assist**: Click **AI Assist (Optional)** in the top bar to enter your own [OpenRouter](https://openrouter.ai/) API key. This unlocks cached `typesafe/jev-1.14` ranking presets (*Best Written Overall*, *Short & Punchy*, *Detailed Customer Stories*).
4. **Save Selection Tabs**: Create separate tabs per language, storefront window, or screen orientation (e.g., *Main Window (EN)*, *Vetrina (IT)*, *16:9 Display*).
5. **Store & QR Setup**: Configure your business name, review link for the QR code, and toggle whether the QR code appears on the main poster.
6. **Export**: Export your single-page poster and standalone counter QR card as crisp **vector PDF** or **SVG**.

---

## Local Data Directory

By default, MyBestReviews stores its SQLite database and local settings in:
- `~/MyBestReviews`

You can override the data directory when launching from the command line:
```bash
mybestreviews --data-dir /path/to/custom-folder
```
