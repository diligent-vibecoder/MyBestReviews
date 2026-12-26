# Posters, Tabs & Exports

MyBestReviews is designed around a single-page storefront workflow: every poster renders to exact print or screen dimensions with **zero scrolling** and deterministic TrueType text measurement so no review is ever clipped mid-sentence.

---

## 1. Offline Filtering & Language Detection

In the left pane (**1. Browse & Filter Reviews**), every filter works **100% offline**:

- **Auto-Detected Languages & Mini Flags**: Reviews are automatically tagged by language locally using lexical + trigram detection, displaying a tiny vector language flag in both the left curation list and on the printed poster sheet. Click any language pill (e.g. `English`, `Italiano`, `Français`) to focus on a single language, or `All / Mixed` to view all reviews together. Long reviews appear truncated to 3 lines in the left column and expand on click while remaining 100% uncut on the poster.
- **Re-Tagging Short Reviews**: If a one-word exclamation like *"Top!"* or *"Super!"* is tagged `Short/All`, you can adjust its language badge using the small dropdown on that review card. This is the only editable metadata on a review—its text remains untouched.
- **Minimum Score & Date Range**: Filter by `5.0 only`, `4.0+`, `3.0+`, or `1.0+`, and narrow by `All time`, `Last 30 days`, `Last 6 months`, `Last 12 months`, or a custom date range.
- **Sort Order**: Sort offline by **Most Recent First** or **Highest Rated First**, or choose an optional AI preset when AI Assist is unlocked.

---

## 2. Saved Selection Tabs

Use the tabs bar beneath the header to keep multiple independent display boards per platform—for example:

- *Main Display (English)* — A4 Portrait, English 5-star reviews
- *Vetrina Italiano* — A4 Landscape, Split Sidebar, Italian reviews
- *Counter TV (16:9)* — Digital Screen Landscape, Spotlight Hero

Each tab independently remembers its **filters**, **selected reviews & exact manual order** (drag-and-drop directly on the poster sheet, drag from the left column onto the sheet, drag off the sheet to remove, or `↑` / `↓` buttons), and **layout settings**. Use **+ New Selection**, **Duplicate**, **Rename**, and **Delete** to manage boards.

---

## 3. Templates, Formats & Auto-Fit 1 Page

In the right pane (**Single-Page Display & Export**):

| Control | Options |
| :--- | :--- |
| **Template** | Classic Top-Header Grid · Split Sidebar Showcase · Spotlight Hero + Grid |
| **Format** | A4 Print (`210 × 297 mm`) · US Letter Print · Digital Screen (`16:9` / `9:16`) |
| **Orientation** | Portrait · Landscape |
| **Score Header Size** | Compact (S) · Standard (M) · Large (L) · Hero Banner (XL) |
| **Review Font Size** | **Auto-Fit 1 Page** (recommended) or manual `8–20 pt` slider with live overflow warning |
| **Toggles** | Show QR on main page · Show language flags · Include owner replies · Show "Translated by Google" (Google Maps) |

!!! note "Overflow Protection"
    When **Auto-Fit 1 Page** is enabled, the layout engine computes exact text wrapping using bundled Inter TrueType metrics and picks the largest readable font size and column count that fits uncut on a single page. If you switch to manual font sizing and exceed the page height, a yellow warning pill reports the exact overflow in points before you export.

---

## 4. Main Poster QR vs. Standalone Counter QR Card

- Toggle **Show QR on main page** off to reclaim extra room for review cards on your main poster.
- Switch the preview toggle to **Separate QR Card** to inspect the dedicated printable **A6 counter / table-tent QR card**, which is always generated from your store's review link.

---

## 5. Interface Language vs. Poster Label Language

- **Interface Language (`EN` | `IT` in the top bar)**: Translates only the desktop app UI (menus, filters, buttons, modals).
- **Poster Label Language (inside *Store & QR Setup*)**: Controls the printed strings on your exported poster and QR card—such as *"Based on N reviews"*, *"Leave us a review"*, *"Response from the owner"*, and permanent calendar dates—in **English, Italiano, Français, Deutsch, Español, Português, or Nederlands**.

---

## 6. Exporting Vector PDF & SVG

Click **Export Page PDF**, **Export Page SVG**, **Export QR Card PDF**, or **QR SVG**. Every export:

1. Triggers an immediate download in the app.
2. Saves a timestamped copy automatically into `~/MyBestReviews/exports/` (with a one-click **Open Exports Folder** button in the confirmation toast).
3. Embeds crisp vector shapes and Inter fonts so prints stay razor-sharp at any DPI.
