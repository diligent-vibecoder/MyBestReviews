# Importing Real Reviews

MyBestReviews opens in **Demo Mode** so you can experiment with templates, language tabs, and font sizing before connecting your business. As soon as you import your real reviews for a platform (**Google Maps** or **Tripadvisor**), the app switches that workspace to **Live Mode** and removes the demo watermark permanently.

!!! tip "Separate Workspaces"
    Google Maps and Tripadvisor maintain completely separate store profiles, review archives, and saved selection tabs. You can use one or both independently.

---

## Google Maps Reviews

Click the **`?`** button in the top bar while on the **Google Maps** workspace to open the import modal.

=== "Option A: Google Takeout (Recommended)"

    Works immediately in 2 minutes for any verified Google Business Profile owner—no Google Cloud API approval required—and exports **100% of your historical reviews**.

    1. Sign into [takeout.google.com](https://takeout.google.com/) with your business owner Google account.
    2. Click **Deselect all**, scroll down, and check only **Google Business Profile**.
    3. Click **Next step → Create export** and download the `.zip` archive when ready.
    4. In MyBestReviews, optionally enter a custom **Store Display Name** and your **"Write a Review" QR link** (found in Google Business Profile → *Ask for reviews*).
    5. Select the downloaded `.zip` (or extracted `reviews.json`) and click **Import Official Google Takeout & Exit Demo Mode**.

=== "Option B: Google Business Profile OAuth 2.0 API"

    Best if you already have approved Google Business Profile API quota and want 1-click live sync against `accounts.locations.reviews.list`.

    1. Your Google Business Profile must be verified for **60+ days** and list a website.
    2. Create a project in [Google Cloud Console](https://console.cloud.google.com/) (new projects start with `0 QPM` quota) and submit Google's *Business Profile API Access Request* form.
    3. Once approved, enable *My Business Account Management API* and *Business Information API*, then create an **OAuth 2.0 Desktop Client ID**.
    4. Paste your **Client ID** and **Client Secret** in MyBestReviews and click **Sign in with Google & Sync All Reviews**.

---

## Tripadvisor Reviews

Switch to **Tripadvisor** in the top bar and click **`?`** to open the Tripadvisor setup modal.

=== "Option A: Tripadvisor Content API (Free Tier)"

    Tripadvisor's official Content API provides instant free developer keys (5,000 calls/month) and fetches your live bubble rating, total review count, and up to **5 official reviews per language** (e.g., 5 English + 5 Italian + 5 French + 5 German + 5 Spanish).

    1. Create a free developer key at [tripadvisor.com/developers](https://www.tripadvisor.com/developers).
    2. Paste your API key and your business's Tripadvisor URL (containing `-d1234567-`) or numeric Location ID.
    3. Click **Fetch Official Tripadvisor Reviews & Exit Demo Mode**.

=== "Option B: Read-Only JSON or CSV Archive"

    Because the official Tripadvisor Content API caps at 5 reviews per language, you can import a larger historical JSON or CSV export from your Management Center or review archive tool.

    1. Enter your **Store Display Name** and **"Write a Review" QR link**.
    2. Choose your `.json` or `.csv` file and click **Import Archive & Exit Demo Mode**.

---

## Verbatim Integrity & Google Translations

- **Read-Only Storage**: Every imported review is stored verbatim in SQLite (`mybestreviews.db`). Comment text, ratings, author names, and timestamps cannot be modified.
- **Automatic Translation Separation**: Google exports often concatenate `(Translated by Google)` alongside `(Original)`. MyBestReviews detects and splits these blocks automatically so your reviews always appear in the **customer's original language** by default.
- **Optional Translation Toggle**: On the Google Maps workspace, you can enable **Show "Translated by Google" when available** in the layout toolbar to display Google's translation with clear attribution.
- **Switching Back to Demo Mode**: You can toggle between Demo Mode and Verified Live Store Reviews at any time in **Store & QR Setup**.
