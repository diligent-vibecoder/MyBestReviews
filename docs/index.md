# MyBestReviews

**MyBestReviews** is a lightweight **Tauri v2 + Rust + SQLite** desktop app that helps small shops, cafés, bakeries, and restaurants turn their authentic **Google Maps** and **Tripadvisor** customer reviews into crisp, single-page printable posters and digital display screens—exported as **vector PDF & SVG**, with **zero scrolling** and **zero review editing**.

```mermaid
flowchart LR
    A["Import Real Reviews\n(Google Takeout / OAuth / Tripadvisor)"] --> B["Local SQLite Archive\n(100% Verbatim & Read-Only)"]
    B --> C["Offline Filters & Optional Jev AI\n(Language, Rating, Date)"]
    C --> D["Saved Selection Tabs\n(e.g. Window EN, Vetrina IT, 16:9)"]
    D --> E["Single-Page Vector Poster\n& Counter QR Card (PDF / SVG)"]
```

---

## Key Highlights

- **Dedicated Google Maps & Tripadvisor Workspaces**: Switch cleanly between Google Maps (blue accent + gold stars) and Tripadvisor (emerald green + rating bubbles) in strict high-contrast light mode.
- **100% Verbatim & Uneditable Reviews**: Customer comments, star/bubble scores, author names, and dates are stored read-only in a local SQLite database. Appended `(Translated by Google)` blocks are separated automatically so reviews stay in their original language by default, with an optional attributed toggle.
- **Bilingual Interface (`EN` / `IT`) + 7 Poster Label Languages**: Switch the app interface between **English** and **Italiano** in one click from the top bar, independently from the printed poster's label language (`en`, `it`, `fr`, `de`, `es`, `pt`, `nl`).
- **Offline Filtering + Optional AI Quality Ranking**: Instant local language detection, minimum score, and date filters work completely offline with no API key. Optionally connect OpenRouter (`typesafe/jev-1.14`) to rank reviews by writing clarity, specificity, and warmth—scoped per language.
- **Multiple Saved Selection Tabs**: Maintain separate review boards per storefront window, language, or screen orientation with **Auto-Fit 1 Page** typography and overflow protection.
- **Main Poster + Standalone Counter QR Card**: Toggle the *"Leave us a review"* QR code on or off the main sheet while always generating a separate printable A6 counter QR card.

---

## Where to Go Next

- **[Installation & First Launch](installation.md)** — 1-click installers for Windows (`.exe`/`.msi`), macOS Apple Silicon & Intel (`.dmg` + Gatekeeper instructions), and Linux (`.deb`, `.AppImage`, `.rpm`), plus building from source.
- **[Importing Real Reviews](importing-reviews.md)** — Exit Demo Mode and remove the watermark using Google Takeout, Google Business Profile OAuth 2.0, Tripadvisor Content API, or a read-only JSON/CSV archive.
- **[Posters, Tabs & Exports](posters-and-exports.md)** — Curate saved selection tabs, choose templates and page formats (A4, US Letter, 16:9/9:16), tune Auto-Fit typography, and export vector PDF & SVG sheets.
- **[Optional AI Ranking & Releases](ai-ranking-and-building.md)** — Set up optional OpenRouter `typesafe/jev-1.14` ranking, test decision queries, create encrypted family activation codes, and cut automated GitHub Releases.

---

## Frequently Asked Questions

### Is MyBestReviews free?

Yes. MyBestReviews is released into the public domain under **CC0 1.0 Universal**. Every core feature—importing reviews, offline language detection, filtering, saved tabs, single-page layout, and vector PDF/SVG export—works **100% offline and free** with no account or API key required.

### Why does the app start in Demo Mode with a watermark?

Public scraping of Google Maps and Tripadvisor is restricted, and standard public map widgets only return 5 sample reviews. MyBestReviews opens in **Demo Mode** with realistic multi-language sample reviews and a diagonal watermark so you can explore layouts immediately. As soon as you import your own verified store reviews, the watermark is removed permanently.

### Can I edit a customer's review text?

No—by design. MyBestReviews is built for **authentic storefront trust**: imported comments, ratings, author names, and timestamps are strictly read-only. The only review metadata you can adjust is reassigning a review's detected language tag (for example, re-bucketing a one-word review like *"Super!"*).

### Does changing the interface language (`EN` / `IT`) change my poster?

No. The **`EN` | `IT`** toggle in the top bar changes only the application interface. Printed poster headings (*"Based on N reviews"*, dates, and QR prompts) are controlled separately by **Poster Label Language** inside **Store & QR Setup** (supporting English, Italiano, Français, Deutsch, Español, Português, and Nederlands).
