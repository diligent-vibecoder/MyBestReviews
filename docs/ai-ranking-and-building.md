# Optional AI Ranking & Releases

## Optional AI Quality Ranking (Jev)

Small businesses can curate reviews entirely by hand with zero API keys. When you have hundreds of reviews and want help surfacing the most articulate ones, you can optionally enable **AI Assist** powered by [OpenRouter](https://openrouter.ai/) (`typesafe/jev-1.14`).

### How It Works

- **Language-Scoped Scoring**: Click **AI Assist (Optional)** in the top bar and enter either a personal OpenRouter API key or a family Activation Code.
- **Cached in SQLite**: Each review is evaluated once and cached locally in `review_jev_scores` across three rubric dimensions:
  - **Clarity** — how smoothly and naturally the review reads at a glance on a storefront poster
  - **Specificity** — concrete details about products, food, craftsmanship, or service
  - **Warmth** — genuine customer delight that invites passers-by inside
- **Ranking Presets**:
  - **Best Written Overall** — balanced clarity, specificity, and warmth
  - **Short & Punchy Quotes** — favors concise, vivid quotes ideal for compact cards
  - **Detailed Customer Stories** — highlights rich multi-sentence experiences
- **Optional Specialty Boost**: Enter a phrase (e.g., `handmade pasta` or `pistachio gelato`) to boost reviews that positively mention your signature offering.
- **Stateless Query Tester**: Open **Test AI Queries** to paste arbitrary review text (or pick an existing review), inspect offline language detection, and view raw probability distributions and request/response JSON without modifying your database.

!!! tip "Set a Spending Cap on OpenRouter"
    Even though Jev scores are cached locally so each review is only scored once, it is good practice to create an OpenRouter key with a small spending cap (e.g. $2–$5).

---

## Private Builds with Encrypted Family Activation Codes

Public releases ship with an empty `src-tauri/activation_bundle.json` so anyone can enter their own OpenRouter key. If you want to build a private installer for family or friends that shares one OpenRouter key behind friendly activation codes (encrypted with **PBKDF2-HMAC-SHA256 + AES-256-GCM**):

```bash
cargo run --manifest-path src-tauri/Cargo.toml -- admin create-codes \
  --openrouter-key "sk-or-v1-YOUR-KEY" \
  --code "Nonna Bakery=NONNA-2026" \
  --code "Uncle Gelato=MARCO-2026" \
  --out src-tauri/activation_bundle.json
```

Then run `npm run build` locally.

!!! warning "Keep Private Bundles Out of Public Repos"
    Do **not** commit a populated `src-tauri/activation_bundle.json` to a public repository if you want to keep your shared key restricted to your family codes.

---

## Automated CI, Docs & GitHub Releases

The repository includes three GitHub Actions workflows:

- **`.github/workflows/ci.yml`** — runs `cargo test` on Ubuntu on every push and pull request to `main`.
- **`.github/workflows/docs.yml`** — builds this bilingual MkDocs Material site (`mkdocs build --strict`) and deploys it to GitHub Pages whenever `docs/**` or `mkdocs.yml` changes on `main`.
- **`.github/workflows/release.yml`** — builds native installers for **Windows** (`.exe`, `.msi`), **macOS** (Apple Silicon & Intel `.dmg`), and **Linux** (`.deb`, `.AppImage`, `.rpm`), normalizes them to evergreen OS filenames, and publishes them to a GitHub Release.

### Cutting a New Release

1. Update the version across all project manifests:
   - `package.json`
   - `src-tauri/Cargo.toml` (and `src-tauri/Cargo.lock`)
   - `src-tauri/tauri.conf.json`
2. Commit the version bump to `main`.
3. Create and push a matching `v*` tag:
   ```bash
   git tag v0.2.0
   git push origin main --tags
   ```
4. Once **Build & Publish Release** finishes, the GitHub Release and all 1-click download links update automatically.
