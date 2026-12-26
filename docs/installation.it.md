# Installazione e Primo Avvio

## Scarica l'App Desktop

Scarica il programma di installazione precompilato per il tuo sistema operativo da [GitHub Releases](https://github.com/diligent-vibecoder/MyBestReviews/releases/latest):

| Sistema Operativo | Installer Principale (Download 1-Click) | Formati Alternativi |
| :--- | :--- | :--- |
| **Windows** (x64) | [**Scarica Setup `.exe`**](https://github.com/diligent-vibecoder/MyBestReviews/releases/latest/download/MyBestReviews_Windows_x64-setup.exe) | [Installer `.msi`](https://github.com/diligent-vibecoder/MyBestReviews/releases/latest/download/MyBestReviews_Windows_x64.msi) |
| **macOS** (Apple Silicon M1–M4) | [**Scarica `.dmg` (Apple Silicon)**](https://github.com/diligent-vibecoder/MyBestReviews/releases/latest/download/MyBestReviews_macOS_AppleSilicon.dmg) | — |
| **macOS** (Intel x64) | [**Scarica `.dmg` (Intel x64)**](https://github.com/diligent-vibecoder/MyBestReviews/releases/latest/download/MyBestReviews_macOS_Intel.dmg) | — |
| **Linux** (x86_64) | [**Scarica `.deb` (Ubuntu / Debian)**](https://github.com/diligent-vibecoder/MyBestReviews/releases/latest/download/MyBestReviews_Linux_amd64.deb) | [`.AppImage` (Universale)](https://github.com/diligent-vibecoder/MyBestReviews/releases/latest/download/MyBestReviews_Linux_amd64.AppImage) · [`.rpm` (Fedora / RHEL)](https://github.com/diligent-vibecoder/MyBestReviews/releases/latest/download/MyBestReviews_Linux_x86_64.rpm) |

---

## Installare Build Non Firmate

!!! warning "Installer precompilati non firmati"
    Gli installer su GitHub Releases non sono attualmente firmati digitalmente. Il sistema operativo potrebbe mostrare un avviso di sicurezza una tantum al primo avvio.

=== "Windows"

    1. Scarica `MyBestReviews_Windows_x64-setup.exe` (oppure `.msi`) e fai doppio clic.
    2. Se **Windows Defender SmartScreen** mostra *"PC protetto da Windows"*, clicca **Ulteriori informazioni** → **Esegui comunque**.
    3. Completa la procedura guidata e avvia **MyBestReviews** dal menu Start.

=== "macOS"

    1. Scarica il file `.dmg` adatto al tuo Mac:
       - **Apple Silicon** (`M1` / `M2` / `M3` / `M4`)
       - **Intel x64**
    2. Apri il `.dmg` e trascina **MyBestReviews** in **Applicazioni**.
    3. Se macOS segnala che l'app è *"danneggiata"* o *"non può essere aperta perché lo sviluppatore non è verificato"*, rimuovi una volta sola l'attributo di quarantena dal **Terminale**:
       ```bash
       xattr -cr /Applications/MyBestReviews.app
       ```
    4. Avvia normalmente **MyBestReviews** da **Applicazioni**.

=== "Linux"

    - **Debian / Ubuntu (`.deb`)**:
      ```bash
      sudo apt install ./MyBestReviews_Linux_amd64.deb
      ```
    - **AppImage Universale (`.AppImage`)**:
      ```bash
      chmod +x MyBestReviews_Linux_amd64.AppImage
      ./MyBestReviews_Linux_amd64.AppImage
      ```
    - **Fedora / RHEL (`.rpm`)**:
      ```bash
      sudo dnf install ./MyBestReviews_Linux_x86_64.rpm
      ```

---

## Primo Avvio e Lingua dell'Interfaccia

Al primo avvio, MyBestReviews rileva automaticamente la lingua del sistema (impostando **Italiano** se il sistema/browser è in italiano, altrimenti **English**) e si apre in **modalità demo** con recensioni di esempio multilingua.

- Clicca **`EN`** o **`IT`** in alto a destra in qualsiasi momento per cambiare istantaneamente la lingua dell'interfaccia.
- Clicca il pulsante **`?`** o il badge **MODALITÀ DEMO** nella barra superiore per aprire la guida integrata e importare le recensioni reali del tuo negozio.

---

## Cartella Dati Locale

Per impostazione predefinita, MyBestReviews salva il database SQLite locale (`mybestreviews.db`), i PDF/SVG esportati (`exports/`) e le impostazioni in:

```text
~/MyBestReviews
```

Puoi specificare una cartella personalizzata da riga di comando:

```bash
mybestreviews --data-dir /percorso/cartella-personalizzata
```

---

## Compilare da Sorgente

### Prerequisiti

- **Rust** (toolchain stabile tramite [rustup](https://rustup.rs/))
- **Node.js** (LTS, usato solo per il bundler `@tauri-apps/cli`)
- [Prerequisiti di sistema Tauri v2](https://v2.tauri.app/start/prerequisites/):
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
  - **Windows**: Microsoft C++ Build Tools & WebView2 (preinstallato su Windows 10/11)

### Comandi di Esecuzione e Build

```bash
# Installa la CLI di Tauri
npm install

# Esegui unit test e integration test in Rust
cargo test --manifest-path src-tauri/Cargo.toml

# Avvia l'app desktop in modalità sviluppo
cargo run --manifest-path src-tauri/Cargo.toml

# Oppure avvia un server locale di anteprima HTTP (senza finestra nativa)
cargo run --manifest-path src-tauri/Cargo.toml -- serve --port 8788

# Genera gli installer nativi (output in src-tauri/target/release/bundle/)
npm run build
```
