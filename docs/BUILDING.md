# Building & Releasing

## Prerequisites

- **Rust** (stable toolchain via [rustup](https://rustup.rs/))
- **Node.js** (LTS, used only for the `@tauri-apps/cli` bundler)
- **Platform system dependencies** (standard [Tauri v2 prerequisites](https://v2.tauri.app/start/prerequisites/)):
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

---

## Local Development & Testing

```bash
# Install the Tauri CLI devDependency
npm install

# Run all Rust unit & integration tests
cargo test --manifest-path src-tauri/Cargo.toml

# Launch the desktop app in dev mode
cargo run --manifest-path src-tauri/Cargo.toml

# Or run the standalone loopback HTTP preview server (no native window)
cargo run --manifest-path src-tauri/Cargo.toml -- serve --port 8788
```

---

## Building Local Installers

```bash
npm install
npm run build
```

Generated installers are placed under `src-tauri/target/release/bundle/`.

---

## Automated Releases (GitHub Actions)

The repository includes two workflows:
- **`.github/workflows/ci.yml`** — runs `cargo test` on every push and pull request to `main`.
- **`.github/workflows/release.yml`** — builds installers for **Windows** (`.msi`, `.exe`), **macOS** (`.dmg` for Apple Silicon + Intel), and **Linux** (`.AppImage`, `.deb`, `.rpm`), renames them to evergreen OS filenames, and publishes them directly to a GitHub Release.

### Cutting a New Release

1. Update the version number in all three files:
   - `package.json`
   - `src-tauri/Cargo.toml`
   - `src-tauri/tauri.conf.json`
2. Commit the version bump to `main`.
3. Create and push a matching `v*` tag:
   ```bash
   git tag v0.2.0
   git push origin main --tags
   ```
4. Wait for the **Build & Publish Release** workflow to finish — the new release and 1-click README download links update automatically.

You can also trigger the **Release** workflow manually from the **Actions** tab via **Run workflow**.

---

## Optional: Private Builds with Encrypted Family Activation Codes

Public builds ship with an empty `src-tauri/activation_bundle.json` so users can enter their own OpenRouter API key. If you want to build a private installer for family or friends with pre-encrypted PBKDF2-HMAC-SHA256 + AES-256-GCM activation slots:

```bash
cargo run --manifest-path src-tauri/Cargo.toml -- admin create-codes \
  --openrouter-key "sk-or-v1-YOUR-KEY" \
  --code "Nonna Bakery=NONNA-2026" \
  --code "Uncle Gelato=MARCO-2026" \
  --out src-tauri/activation_bundle.json
```

Then run `npm run build` locally. Do **not** commit a populated `activation_bundle.json` to a public repository if you want to keep your codes private.
