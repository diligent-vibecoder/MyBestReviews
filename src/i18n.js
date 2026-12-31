(function () {
  "use strict";

  const STORAGE_KEY = "mbr_ui_lang";
  const SUPPORTED_LANGS = ["en", "it"];

  const DICTS = {
    en: {
      // Document & header
      "doc.title": "MyBestReviews — Storefront Review Showcase & Poster Generator",
      "app.subtitle": "Authentic Storefront Review Posters & QR Cards",
      "header.platformAria": "Review Platform",
      "header.uiLangAria": "Interface Language",
      "header.uiLangEnTitle": "Switch interface language to English",
      "header.uiLangItTitle": "Passa la lingua dell'interfaccia all'italiano",
      "header.storeStatusTitle": "Select store or connect real verified reviews",
      "header.demoModeBadge": "DEMO MODE · {store}",
      "header.liveStatusBadge": "{store} · {rating} ({count})",
      "header.guideBtnAria": "How to exit Demo Mode and load all real reviews",
      "header.storeSettings": "Settings",
      "header.aiOptional": "AI Assist (Optional)",
      "header.aiActive": "AI Assist · Active ({label})",

      // Selection tabs bar
      "tabs.sectionAria": "Saved review selections",
      "tabs.listAria": "Saved selection boards",
      "tabs.new": "+ New Selection",
      "tabs.addTitle": "Add new selection tab",
      "tabs.duplicate": "Duplicate",
      "tabs.duplicateTitle": "Duplicate current selection tab",
      "tabs.rename": "Rename",
      "tabs.renameTitle": "Rename current selection tab",
      "tabs.renameInlineTitle": "Rename tab",
      "tabs.delete": "Delete",
      "tabs.deleteTitle": "Delete current selection tab",
      "tabs.promptNew": "Name for new review selection tab (e.g. 'Italiano', 'English Landscape'):",
      "tabs.promptNewDefault": "New Selection",
      "tabs.promptRename": "Rename selection tab:",
      "tabs.confirmDelete": "Delete selection tab \"{name}\"?",

      // Left pane: filters
      "filters.heading": "1. Browse & Filter Reviews",
      "filters.integrityNote": "Verbatim & uneditable",
      "filters.toggleSectionTitle": "Collapse or expand filters",
      "filters.languagesLabel": "Languages",
      "filters.offlineTag": "Auto-detected offline · No API key needed",
      "filters.langGroupAria": "Filter by detected review language",
      "filters.allMixed": "All / Mixed ({count})",
      "filters.minRatingLabel": "Minimum Score",
      "filters.minRating5": "5.0 only (Top score)",
      "filters.minRating4": "4.0 and above",
      "filters.minRating3": "3.0 and above",
      "filters.minRating1": "All ratings (1.0+)",
      "filters.datePresetLabel": "When Written",
      "filters.dateAll": "All time",
      "filters.date30d": "Last 30 days",
      "filters.date6m": "Last 6 months",
      "filters.date12m": "Last 12 months",
      "filters.dateCustom": "Custom date range",
      "filters.dateFrom": "From",
      "filters.dateTo": "To",
      "filters.sortOrderLabel": "Sort Order",
      "filters.sortRecent": "Most Recent First (Offline)",
      "filters.sortHighest": "Highest Rated First (Offline)",
      "filters.sortBestOverall": "AI: Best Written Overall — by Language (Jev)",
      "filters.sortShortPunchy": "AI: Short & Punchy Quotes — by Language (Jev)",
      "filters.sortDetailed": "AI: Detailed Customer Stories — by Language (Jev)",
      "filters.aiSummary": "Optional AI Quality Ranking & Query Tester (Jev)",
      "filters.aiCaption":
        "Completely optional: small shops can read & check reviews manually. When activated, Jev scores writing clarity, specificity, and warmth—scoped by language.",
      "filters.runJev": "Rank with Jev AI",
      "filters.runJevLang": "Rank {lang} with Jev",
      "filters.runJevAll": "Rank All Languages with Jev",
      "filters.runJevBusy": "Scoring with Jev...",
      "filters.openTester": "Test AI Queries",
      "filters.specialtyPlaceholder": "Optional specialty boost (e.g. handmade pasta)",
      "filters.specialtyAria": "Specialty boost phrase for Jev decision model",
      "filters.applySpecialty": "Apply",

      // Left pane: review lists
      "selected.headingPrefix": "2. Highlighted on This Page",
      "selected.pickTop4": "Pick Top 4",
      "selected.pickTop4Title": "Replace selection with top 4 ranked reviews",
      "selected.clear": "Clear",
      "selected.toggleSectionTitle": "Collapse or expand selected list",
      "selected.caption": "Drag reviews onto the page (or drag cards directly on the sheet to reorder).",
      "selected.empty": "Drag reviews from below onto the page, click '+ Add', or use 'Pick Top 4'.",
      "candidates.headingPrefix": "3. Matching Reviews",
      "candidates.groupBestWritten": "{lang} — Best Written ({count})",
      "candidates.pickTopN": "Pick Top {count}",
      "review.addBtn": "+ Add",
      "review.addBtnAria": "Add review by {author} to page",
      "review.onPageBadge": "✓ #{num}",
      "review.removeBtnAria": "Remove review by {author} from page",
      "review.makeFirstTitle": "Move to #1",
      "review.dragHandleTitle": "Drag onto page or drag to reorder",
      "review.sheetDragTitle": "Drag to reorder on page",
      "review.readMore": "Read more",
      "review.showLess": "Show less",
      "drag.slotBadge": "Slot #{num}",
      "drag.removeBadge": "✕ Remove from page",
      "review.moveEarlierAria": "Move review by {author} earlier",
      "review.moveLaterAria": "Move review by {author} later",
      "review.rankInLang": "#{rank} in {lang}",
      "review.jevBadgeTitle": "Clarity {clarity}% · Specificity {specificity}% · Warmth {warmth}%",
      "review.langTagAria": "Language tag for review by {author}",
      "review.langUnd": "Short",
      "review.emptyText": "(Rating without written comment)",
      "review.googleTransNote": "Translated by Google available: \"{text}\"",
      "review.ownerReplyNote": "Owner reply: \"{text}\"",

      // Right pane: layout & preview
      "preview.heading": "Single-Page Display & Export",
      "preview.modeGroupAria": "Preview sheet selector",
      "preview.modePoster": "Main Review Page",
      "preview.modeQr": "Separate QR Card",
      "preview.expandBtn": "Expand",
      "preview.expandTitle": "Expand page preview to full window (without exporting)",
      "preview.expandHeading": "Expanded Page Preview",
      "preview.expandCloseAria": "Close expanded preview",
      "preview.zoomGroupAria": "Preview zoom controls",
      "preview.zoomOutTitle": "Zoom out",
      "preview.zoomFit": "Fit",
      "preview.zoomFitTitle": "Fit whole page to window",
      "preview.zoomInTitle": "Zoom in",
      "layout.template": "Template",
      "layout.templateClassic": "Classic Top-Header Grid",
      "layout.templateSidebar": "Split Sidebar Showcase",
      "layout.templateSpotlight": "Spotlight Hero + Grid",
      "layout.format": "Format",
      "layout.formatA4": "A4 Print (210 × 297 mm)",
      "layout.formatLetter": "US Letter Print",
      "layout.formatScreen": "Digital Screen (16:9 / 9:16)",
      "layout.orientation": "Orientation",
      "layout.orientationPortrait": "Portrait",
      "layout.orientationLandscape": "Landscape",
      "layout.headerSize": "Score Header Size",
      "layout.headerCompact": "Compact (S)",
      "layout.headerStandard": "Standard (M)",
      "layout.headerLarge": "Large (L)",
      "layout.headerHero": "Hero Banner (XL)",
      "layout.fontSize": "Review Font Size",
      "layout.autoFit": "Auto-Fit 1 Page",
      "layout.showQr": "QR: Leave a review",
      "layout.showReadQr": "QR: Read reviews",
      "layout.showFlags": "Show language flags",
      "layout.ownerReplies": "Include owner replies",
      "layout.googleTrans": "Show \"Translated by Google\" when available",
      "fit.ok": "✓ Fits uncut on 1 page · {cols} col · {pt} pt",
      "fit.overflow":
        "Selected reviews exceed 1 page by {overflow} pt. Switch Font Size to Auto-Fit, lower font size, shrink the header, or uncheck 1 review so no text is clipped.",
      "fit.overflowGeneric": "Page overflow — switch to Auto-Fit or remove 1 review",
      "export.posterPdf": "Export Page PDF",
      "export.posterSvg": "Export Page SVG",
      "export.qrCard": "Export QR Card",
      "export.qrCardTitle": "Choose QR card layout (Read, Write, or Both) and export",
      "export.qrPdf": "Export QR Card PDF",
      "export.qrPdfTitle": "Print the 'Add your review' QR card separately",
      "export.qrSvg": "QR SVG",
      "export.qrSvgTitle": "Export separate vector QR card as SVG",
      "exportQrModal.title": "Export QR Card",
      "exportQrModal.closeAria": "Close QR card export",
      "exportQrModal.shapeLabel": "Format",
      "exportQrModal.shapePortrait": "Portrait",
      "exportQrModal.shapeLandscape": "Landscape",
      "exportQrModal.shapeSquare": "Square",
      "exportQrModal.editLinks": "Edit QR Links",
      "exportQrModal.legend": "Choose QR card type",
      "exportQrModal.modeRead": "Read Reviews",
      "exportQrModal.modeLeave": "Write a Review",
      "exportQrModal.modeBoth": "Both QR Codes",
      "exportQrModal.svgOnly": "QR SVG only",
      "exportQrModal.svgOnlyTitle": "Export selected QR card as SVG only",
      "exportQrModal.savePdf": "Save as PDF",
      "export.confirmOverflow":
        "Warning: The selected reviews currently overflow the bottom of 1 page at this manual font size.\n\nClick Cancel to switch to Auto-Fit or uncheck a review, or OK to export anyway.",
      "export.saved": "Saved {file} to {path}",
      "export.savedBrowser": "Saved {file}",
      "export.failed": "Export failed: {err}",
      "export.openFolder": "Open Folder",
      "preview.stageAria": "Live single-page vector poster preview",

      // Toasts & generic errors
      "toast.loadWorkspaceError": "Error loading workspace: {err}",
      "toast.updateFailed": "Update failed: {err}",
      "toast.langTagFailed": "Failed to update language badge: {err}",
      "toast.tabCreateFailed": "Could not create tab: {err}",
      "toast.tabDupFailed": "Could not duplicate tab: {err}",
      "toast.tabDeleteFailed": "Could not delete tab: {err}",
      "toast.jevScored": "Jev scored {scope} ({evaluated} newly scored, {cached} cached/skipped).",
      "toast.allLanguages": "all languages",
      "toast.storeSaved": "Store settings updated.",
      "toast.settingsSaved": "Settings saved.",
      "toast.titleSaved": "Store header info updated.",
      "toast.qrSaved": "QR code links updated.",
      "toast.aiActivated": "AI Ranking activated ({label}).",
      "toast.personalKeySaved": "Personal OpenRouter key saved and activated.",
      "toast.aiCleared": "AI key deactivated.",
      "toast.testerNeedsKey": "Enter an Activation Code or OpenRouter key in 'AI Assist (Optional)' to run live Jev queries.",
      "toast.takeoutMissingFile": "Please choose your Google Takeout .zip or reviews.json file first.",
      "toast.takeoutImporting": "Importing Takeout...",
      "toast.takeoutDone": "Imported {count} verified Google reviews! Demo watermark removed.",
      "toast.goauthMissing": "Enter both your Google OAuth Client ID and Client Secret.",
      "toast.goauthBusy": "Complete sign-in in browser...",
      "toast.goauthDone": "Synced {count} Google Business Profile reviews!",
      "toast.taApiMissing": "Enter both your Tripadvisor Content API key and store URL/ID.",
      "toast.taApiBusy": "Fetching Tripadvisor languages...",
      "toast.taApiDone": "Synced {count} official Tripadvisor reviews! Demo watermark removed.",
      "toast.taFileMissing": "Please select a Tripadvisor JSON or CSV export file.",
      "toast.taFileBusy": "Importing archive...",
      "toast.taFileDone": "Imported {count} Tripadvisor reviews! Demo watermark removed.",

      // Modal 1: Guide & real reviews
      "guide.eyebrowGoogle": "Google Maps — Store Owner Setup",
      "guide.eyebrowTa": "Tripadvisor — Store Owner Setup",
      "guide.title": "Select Store & Load Real Reviews",
      "guide.closeAria": "Close guide",
      "guide.calloutTitle": "Why does Demo Mode have a watermark?",
      "guide.calloutBodyHtml":
        "Public scraping of Google Maps and Tripadvisor is restricted, and standard public map widgets only return 5 sample reviews. In <strong>Demo Mode</strong>, MyBestReviews uses sample reviews with a visible watermark so you can test layouts freely. As the <strong>verified business owner</strong>, connect your real reviews below to remove the watermark permanently.",
      "guide.gA.badge": "Recommended · Works Today in 2 Minutes",
      "guide.gA.title": "Option A: Official Google Takeout Export (.zip or reviews.json)",
      "guide.gA.descHtml":
        "Every verified Google Business Profile owner can export <strong>all</strong> of their historical reviews immediately for free—without waiting for Google Cloud API quota approval!",
      "guide.gA.step1Html":
        "Sign into <a href=\"https://takeout.google.com/\" target=\"_blank\" rel=\"noopener\">takeout.google.com</a> with your business owner Google account.",
      "guide.gA.step2Html":
        "Click <strong>Deselect all</strong>, then scroll down and check only <strong>Google Business Profile</strong>.",
      "guide.gA.step3Html":
        "Click <strong>Next step → Create export</strong> and download the <code>.zip</code> file when ready.",
      "guide.gA.step4Html":
        "Select that <code>.zip</code> file (or extracted <code>reviews.json</code>) below!",
      "guide.gA.storeLabel": "Store Display Name (optional override)",
      "guide.gA.storePlaceholder": "Auto-detected from Google Takeout",
      "guide.gA.qrLabel": "\"Write a Review\" QR Link (from your Google Business Profile → Ask for reviews)",
      "guide.gA.readQrLabel": "\"Read Reviews\" QR Link (your Google Maps place link, optional)",
      "guide.gA.fileLabelHtml": "Select Google Takeout <code>.zip</code> or <code>reviews.json</code>",
      "guide.gA.submit": "Import Official Google Takeout & Exit Demo Mode",
      "guide.gB.badge": "Advanced · Live Direct API Sync",
      "guide.gB.title": "Option B: Google Business Profile OAuth 2.0 API",
      "guide.gB.descHtml":
        "Connect directly to Google's <code>accounts.locations.reviews.list</code> endpoint for 1-click live refresh.",
      "guide.gB.accordionSummary": "How to request Google Business Profile API quota approval",
      "guide.gB.li1Html": "Your Google Business Profile must be verified for <strong>60+ days</strong> and list a website.",
      "guide.gB.li2Html":
        "Create a project in <a href=\"https://console.cloud.google.com/\" target=\"_blank\" rel=\"noopener\">Google Cloud Console</a> (new projects default to <code>0 QPM</code> quota).",
      "guide.gB.li3Html":
        "Submit Google's <em>Business Profile API Access Request</em> form with your Cloud Project Number.",
      "guide.gB.li4Html":
        "Once approved, enable <em>My Business Account Management API</em> &amp; <em>Business Information API</em>, create an <strong>OAuth 2.0 Desktop Client ID</strong>, and enter it below.",
      "guide.gB.cidLabel": "OAuth Desktop Client ID",
      "guide.gB.secretLabel": "OAuth Client Secret",
      "guide.gB.submit": "Sign in with Google & Sync All Reviews",
      "guide.taA.badge": "Official Self-Serve API · Free Tier",
      "guide.taA.title": "Option A: Tripadvisor Content API (Multi-Language Sync)",
      "guide.taA.descHtml":
        "Tripadvisor's free official Content API grants instant keys (5,000 calls/month) and returns your live bubble rating, total review count, and up to <strong>5 official reviews per language</strong> (e.g. 5 English + 5 Italian + 5 French + 5 German + 5 Spanish).",
      "guide.taA.step1Html":
        "Create a free developer key at <a href=\"https://www.tripadvisor.com/developers\" target=\"_blank\" rel=\"noopener\">tripadvisor.com/developers</a>.",
      "guide.taA.step2Html":
        "Paste your API key and your shop's Tripadvisor URL (containing <code>-d1234567-</code>) below.",
      "guide.taA.keyLabel": "Tripadvisor Content API Key",
      "guide.taA.keyPlaceholder": "Paste Tripadvisor API Key",
      "guide.taA.locLabel": "Your Store's Tripadvisor URL or Numeric Location ID",
      "guide.taA.submit": "Fetch Official Tripadvisor Reviews & Exit Demo Mode",
      "guide.taB.badge": "Full Historical Archive",
      "guide.taB.title": "Option B: Import Read-Only JSON or CSV Review Archive",
      "guide.taB.desc":
        "Because Tripadvisor's official API caps at 5 reviews per language, you can also import a larger historical JSON or CSV export from your Management Center or review archive tool. Reviews remain strictly read-only after import.",
      "guide.taB.storeLabel": "Store Display Name",
      "guide.taB.storePlaceholder": "e.g. Osteria Belvedere",
      "guide.taB.qrLabel": "\"Write a Review\" QR Link",
      "guide.taB.readQrLabel": "\"Read Reviews\" QR Link (Tripadvisor listing page, optional)",
      "guide.taB.fileLabel": "Select JSON or CSV Review Export",
      "guide.taB.submit": "Import Archive & Exit Demo Mode",

      // Modal 2: Store settings
      "store.title": "Settings",
      "store.closeAria": "Close settings",
      "store.uiLangLabel": "Interface Language",
      "store.uiScaleLabel": "Interface Size",
      "store.uiScale75": "Extra Compact (75% — Best for small screens)",
      "store.uiScale85": "Compact (85%)",
      "store.uiScale100": "Standard (100%)",
      "store.uiScale115": "Large (115%)",
      "store.uiScale130": "Extra Large (130%)",
      "store.uiScaleCaption": "Adjusts menus, buttons, and panels to fit smaller laptops or make text easier to read. Does not change exported PDFs.",
      "store.nameLabel": "Store Name on Poster",
      "store.subtitleLabel": "Superscript (right of platform logo — optional)",
      "store.subtitlePlaceholder": "e.g. Museo della Cultura Contadina",
      "store.subscriptLabel": "Subscript (below store name — optional)",
      "store.subscriptPlaceholder": "e.g. Via Roma 14 · Open daily 9:00–20:00",
      "store.qrLabel": "Direct \"Leave a Review\" QR Code URL",
      "store.readQrLabel": "\"Read Reviews\" QR Code URL (Google Maps / Tripadvisor page)",
      "store.qrCaption": "Encoded into both the main poster QR code(s) and the separate printable counter QR card.",
      "store.posterLocaleLabel": "Poster Label Language (printed headings, \"Based on N reviews\", QR prompt, dates)",
      "store.modeLabel": "Data Source Mode",
      "store.modeDemo": "Demo Mode (Sample reviews + watermark)",
      "store.modeLiveReady": "Verified Live Store Reviews ({count} loaded — No watermark)",
      "store.modeLiveLocked": "Verified Live Store Reviews (Import real reviews below first)",
      "store.cancel": "Cancel",
      "store.save": "Save Settings",

      // Inline poster hover editors
      "editTitle.heading": "Edit Store Header Info",
      "editTitle.hoverTitle": "Edit superscript, store name, and subscript",
      "editTitle.caption": "Empty fields reclaim space automatically; multi-line text expands the header cleanly.",
      "editTitle.save": "Save",
      "editQr.heading": "Edit QR Code Links",
      "editQr.hoverTitle": "Edit \"Leave a review\" QR link",
      "editReadQr.hoverTitle": "Edit \"Read reviews\" QR link",
      "editQr.save": "Save",

      // Modal 3: Activation
      "act.title": "AI Review Ranking Activation",
      "act.closeAria": "Close activation dialog",
      "act.bannerActive": "✓ AI Ranking is active ({label} · Model: {model}).",
      "act.bannerWithSlots": "Enter your family Activation Code to unlock TypeSafe Jev ({model}) review ranking.",
      "act.bannerNoSlots":
        "Enter your Activation Code (or expand below to paste an OpenRouter API key) to enable live Jev AI ranking.",
      "act.codeLabel": "Enter Your Family / App Activation Code",
      "act.codePlaceholder": "e.g. NONNA-BAKERY-2026",
      "act.unlockBtn": "Activate with Code",
      "act.personalSummary": "Or use your own personal OpenRouter API key",
      "act.personalLabelHtml": "OpenRouter API Key (<code>typesafe/jev-1.14</code>)",
      "act.savePersonalBtn": "Save Personal Key",
      "act.openTester": "Open Query Tester",
      "act.deactivate": "Deactivate / Lock Key",
      "act.close": "Close",

      // Modal 4: Jev query tester
      "tester.eyebrow": "Query Playground (Stateless · Does Not Edit Reviews)",
      "tester.title": "Test Language Detection & All Jev Decision Queries",
      "tester.closeAria": "Close query tester",
      "tester.sourceGroupAria": "Test input source",
      "tester.modeCustom": "Paste Arbitrary Text",
      "tester.modeReview": "Pick Existing Review",
      "tester.ratingLabel": "Rating",
      "tester.reviewPickerLabel": "Choose a review from this store",
      "tester.inputLabel": "Review Text to Test (paste any language or Google \"(Translated by Google)\" text)",
      "tester.inputPlaceholder":
        "Paste any customer review text here to test offline language detection and all Jev decision queries...",
      "tester.offlinePrefix": "Offline Language Detection:",
      "tester.langSummary": "{name} ({code}) · {words} words",
      "tester.transFound": "Google translation block detected & separated automatically",
      "tester.transNone": "Original text only",
      "tester.specialtyPlaceholder": "Optional Specialty Boost question (e.g. mentions handmade pasta or pistachio gelato)",
      "tester.specialtyAria": "Optional specialty boost question to test",
      "tester.runBtn": "Run All Jev Queries",
      "tester.runBusy": "Running All Queries...",
      "tester.presetBest": "Best Written Overall",
      "tester.presetShort": "Short & Punchy",
      "tester.presetDetailed": "Detailed Stories",
      "tester.confBadge": "{score}% · {conf}% conf",
      "tester.rawSummary": "Inspect Raw System One Request & OpenRouter Response JSON",
      "tester.rawReq": "Request Payload",
      "tester.rawResp": "Raw Response",

      // Backend label translations
      "backend.sourceDemo": "Demo Sample Dataset",
      "backend.sourceGbpApi": "Google Business Profile Official API",
      "backend.sourceTakeout": "Google Takeout Official Export ({file})",
      "backend.sourceTaApi": "Tripadvisor Official Content API (Location #{id})",
      "backend.sourceTaFile": "Tripadvisor Archive Import ({file})",
      "backend.personalKeyLabel": "Personal OpenRouter Key",
      "backend.langUnd": "Short",
      "backend.langOther": "Other",
      "backend.defaultAiLabel": "Jev",
    },

    it: {
      // Document & header
      "doc.title": "MyBestReviews — Vetrina Recensioni & Generatore Poster",
      "app.subtitle": "Poster di Recensioni Autentiche & Schede QR",
      "header.platformAria": "Piattaforma recensioni",
      "header.uiLangAria": "Lingua interfaccia",
      "header.uiLangEnTitle": "Switch interface language to English",
      "header.uiLangItTitle": "Passa la lingua dell'interfaccia all'italiano",
      "header.storeStatusTitle": "Seleziona negozio o collega recensioni reali verificate",
      "header.demoModeBadge": "MODALITÀ DEMO · {store}",
      "header.liveStatusBadge": "{store} · {rating} ({count})",
      "header.guideBtnAria": "Come uscire dalla modalità demo e caricare le recensioni reali",
      "header.storeSettings": "Impostazioni",
      "header.aiOptional": "Assistente AI (Opzionale)",
      "header.aiActive": "Assistente AI · Attivo ({label})",

      // Selection tabs bar
      "tabs.sectionAria": "Selezioni recensioni salvate",
      "tabs.listAria": "Schede di selezione salvate",
      "tabs.new": "+ Nuova selezione",
      "tabs.addTitle": "Aggiungi nuova scheda di selezione",
      "tabs.duplicate": "Duplica",
      "tabs.duplicateTitle": "Duplica la scheda di selezione corrente",
      "tabs.rename": "Rinomina",
      "tabs.renameTitle": "Rinomina la scheda di selezione corrente",
      "tabs.renameInlineTitle": "Rinomina scheda",
      "tabs.delete": "Elimina",
      "tabs.deleteTitle": "Elimina la scheda di selezione corrente",
      "tabs.promptNew": "Nome per la nuova scheda di selezione (es. 'Italiano', 'English Orizzontale'):",
      "tabs.promptNewDefault": "Nuova selezione",
      "tabs.promptRename": "Rinomina scheda di selezione:",
      "tabs.confirmDelete": "Eliminare la scheda di selezione \"{name}\"?",

      // Left pane: filters
      "filters.heading": "1. Sfoglia e filtra recensioni",
      "filters.integrityNote": "Integrali e non modificabili",
      "filters.toggleSectionTitle": "Comprimi o espandi i filtri",
      "filters.languagesLabel": "Lingue",
      "filters.offlineTag": "Rilevamento offline · Nessuna chiave API richiesta",
      "filters.langGroupAria": "Filtra per lingua rilevata della recensione",
      "filters.allMixed": "Tutte / Miste ({count})",
      "filters.minRatingLabel": "Punteggio minimo",
      "filters.minRating5": "Solo 5.0 (Massimo)",
      "filters.minRating4": "4.0 e superiore",
      "filters.minRating3": "3.0 e superiore",
      "filters.minRating1": "Tutti i voti (1.0+)",
      "filters.datePresetLabel": "Periodo",
      "filters.dateAll": "Tutto il periodo",
      "filters.date30d": "Ultimi 30 giorni",
      "filters.date6m": "Ultimi 6 mesi",
      "filters.date12m": "Ultimi 12 mesi",
      "filters.dateCustom": "Intervallo personalizzato",
      "filters.dateFrom": "Dal",
      "filters.dateTo": "Al",
      "filters.sortOrderLabel": "Ordine",
      "filters.sortRecent": "Più recenti prima (Offline)",
      "filters.sortHighest": "Voto più alto prima (Offline)",
      "filters.sortBestOverall": "AI: Scritte meglio in assoluto — per lingua (Jev)",
      "filters.sortShortPunchy": "AI: Brevi ed efficaci — per lingua (Jev)",
      "filters.sortDetailed": "AI: Racconti dettagliati — per lingua (Jev)",
      "filters.aiSummary": "Classifica qualità AI opzionale e tester query (Jev)",
      "filters.aiCaption":
        "Completamente opzionale: puoi leggere e scegliere le recensioni manualmente. Se attivato, Jev valuta chiarezza, specificità e calore del testo per ciascuna lingua.",
      "filters.runJev": "Classifica con Jev AI",
      "filters.runJevLang": "Classifica {lang} con Jev",
      "filters.runJevAll": "Classifica tutte le lingue con Jev",
      "filters.runJevBusy": "Valutazione con Jev...",
      "filters.openTester": "Testa query AI",
      "filters.specialtyPlaceholder": "Boost specialità opzionale (es. pasta fatta a mano)",
      "filters.specialtyAria": "Frase di boost specialità per il modello decisionale Jev",
      "filters.applySpecialty": "Applica",

      // Left pane: review lists
      "selected.headingPrefix": "2. In evidenza in questa pagina",
      "selected.pickTop4": "Scegli prime 4",
      "selected.pickTop4Title": "Sostituisci la selezione con le prime 4 recensioni ordinate",
      "selected.clear": "Svuota",
      "selected.toggleSectionTitle": "Comprimi o espandi l'elenco selezionate",
      "selected.caption": "Trascina le recensioni sulla pagina (o riordinale direttamente sul foglio).",
      "selected.empty": "Trascina le recensioni qui sotto sulla pagina, clicca '+ Aggiungi' o usa 'Scegli prime 4'.",
      "candidates.headingPrefix": "3. Recensioni corrispondenti",
      "candidates.groupBestWritten": "{lang} — Scritte meglio ({count})",
      "candidates.pickTopN": "Scegli prime {count}",
      "review.addBtn": "+ Aggiungi",
      "review.addBtnAria": "Aggiungi alla pagina la recensione di {author}",
      "review.onPageBadge": "✓ #{num}",
      "review.removeBtnAria": "Rimuovi dalla pagina la recensione di {author}",
      "review.makeFirstTitle": "Sposta al #1",
      "review.dragHandleTitle": "Trascina sulla pagina o trascina per riordinare",
      "review.sheetDragTitle": "Trascina per riordinare sulla pagina",
      "review.readMore": "Leggi tutto",
      "review.showLess": "Mostra meno",
      "drag.slotBadge": "Posizione #{num}",
      "drag.removeBadge": "✕ Rimuovi dalla pagina",
      "review.moveEarlierAria": "Sposta prima la recensione di {author}",
      "review.moveLaterAria": "Sposta dopo la recensione di {author}",
      "review.rankInLang": "#{rank} in {lang}",
      "review.jevBadgeTitle": "Chiarezza {clarity}% · Specificità {specificity}% · Calore {warmth}%",
      "review.langTagAria": "Tag lingua per la recensione di {author}",
      "review.langUnd": "Breve",
      "review.emptyText": "(Valutazione senza commento scritto)",
      "review.googleTransNote": "Traduzione Google disponibile: \"{text}\"",
      "review.ownerReplyNote": "Risposta del proprietario: \"{text}\"",

      // Right pane: layout & preview
      "preview.heading": "Anteprima pagina singola ed esportazione",
      "preview.modeGroupAria": "Selettore foglio di anteprima",
      "preview.modePoster": "Pagina recensioni",
      "preview.modeQr": "Scheda QR separata",
      "preview.expandBtn": "Espandi",
      "preview.expandTitle": "Espandi l'anteprima della pagina a tutto schermo (senza esportare)",
      "preview.expandHeading": "Anteprima pagina espansa",
      "preview.expandCloseAria": "Chiudi anteprima espansa",
      "preview.zoomGroupAria": "Controlli zoom anteprima",
      "preview.zoomOutTitle": "Rimpicciolisci",
      "preview.zoomFit": "Adatta",
      "preview.zoomFitTitle": "Adatta l'intera pagina alla finestra",
      "preview.zoomInTitle": "Ingrandisci",
      "layout.template": "Modello",
      "layout.templateClassic": "Griglia classica con intestazione",
      "layout.templateSidebar": "Vetrina con barra laterale",
      "layout.templateSpotlight": "Hero in evidenza + griglia",
      "layout.format": "Formato",
      "layout.formatA4": "Stampa A4 (210 × 297 mm)",
      "layout.formatLetter": "Stampa US Letter",
      "layout.formatScreen": "Schermo digitale (16:9 / 9:16)",
      "layout.orientation": "Orientamento",
      "layout.orientationPortrait": "Verticale",
      "layout.orientationLandscape": "Orizzontale",
      "layout.headerSize": "Altezza intestazione voto",
      "layout.headerCompact": "Compatta (S)",
      "layout.headerStandard": "Standard (M)",
      "layout.headerLarge": "Grande (L)",
      "layout.headerHero": "Banner Hero (XL)",
      "layout.fontSize": "Dimensione testo recensioni",
      "layout.autoFit": "Adatta a 1 pagina",
      "layout.showQr": "QR: Lascia recensione",
      "layout.showReadQr": "QR: Leggi recensioni",
      "layout.showFlags": "Mostra bandierine lingua",
      "layout.ownerReplies": "Includi risposte del proprietario",
      "layout.googleTrans": "Mostra \"Tradotto da Google\" se disponibile",
      "fit.ok": "✓ Entra in 1 pagina senza tagli · {cols} col · {pt} pt",
      "fit.overflow":
        "Le recensioni selezionate superano 1 pagina di {overflow} pt. Attiva «Adatta a 1 pagina», riduci il carattere, rimpicciolisci l'intestazione o deseleziona una recensione per evitare tagli.",
      "fit.overflowGeneric": "Contenuto oltre 1 pagina — attiva «Adatta a 1 pagina» o rimuovi una recensione",
      "export.posterPdf": "Esporta PDF pagina",
      "export.posterSvg": "Esporta SVG pagina",
      "export.qrCard": "Esporta scheda QR",
      "export.qrCardTitle": "Scegli il formato della scheda QR (Leggi, Scrivi o Entrambi) ed esporta",
      "export.qrPdf": "Esporta PDF scheda QR",
      "export.qrPdfTitle": "Stampa separatamente la scheda QR \"Lascia una recensione\"",
      "export.qrSvg": "QR SVG",
      "export.qrSvgTitle": "Esporta la scheda QR vettoriale separata come SVG",
      "exportQrModal.title": "Esporta scheda QR",
      "exportQrModal.closeAria": "Chiudi esportazione scheda QR",
      "exportQrModal.shapeLabel": "Formato",
      "exportQrModal.shapePortrait": "Verticale",
      "exportQrModal.shapeLandscape": "Orizzontale",
      "exportQrModal.shapeSquare": "Quadrato",
      "exportQrModal.editLinks": "Modifica link QR",
      "exportQrModal.legend": "Scegli il tipo di scheda QR",
      "exportQrModal.modeRead": "Leggi recensioni",
      "exportQrModal.modeLeave": "Scrivi recensione",
      "exportQrModal.modeBoth": "Entrambi i QR",
      "exportQrModal.svgOnly": "Solo QR SVG",
      "exportQrModal.svgOnlyTitle": "Esporta la scheda QR selezionata solo come SVG",
      "exportQrModal.savePdf": "Salva come PDF",
      "export.confirmOverflow":
        "Attenzione: con questa dimensione manuale del carattere, le recensioni selezionate superano il fondo di 1 pagina.\n\nClicca Annulla per attivare «Adatta a 1 pagina» o rimuovere una recensione, oppure OK per esportare comunque.",
      "export.saved": "Salvato {file} in {path}",
      "export.savedBrowser": "Salvato {file}",
      "export.failed": "Esportazione non riuscita: {err}",
      "export.openFolder": "Apri cartella",
      "preview.stageAria": "Anteprima vettoriale live del poster su pagina singola",

      // Toasts & generic errors
      "toast.loadWorkspaceError": "Errore nel caricamento dell'area di lavoro: {err}",
      "toast.updateFailed": "Aggiornamento non riuscito: {err}",
      "toast.langTagFailed": "Impossibile aggiornare il tag lingua: {err}",
      "toast.tabCreateFailed": "Impossibile creare la scheda: {err}",
      "toast.tabDupFailed": "Impossibile duplicare la scheda: {err}",
      "toast.tabDeleteFailed": "Impossibile eliminare la scheda: {err}",
      "toast.jevScored": "Jev ha valutato {scope} ({evaluated} nuove, {cached} in cache/saltate).",
      "toast.allLanguages": "tutte le lingue",
      "toast.storeSaved": "Impostazioni del negozio aggiornate.",
      "toast.settingsSaved": "Impostazioni salvate.",
      "toast.titleSaved": "Intestazione del negozio aggiornata.",
      "toast.qrSaved": "Link dei codici QR aggiornati.",
      "toast.aiActivated": "Classifica AI attivata ({label}).",
      "toast.personalKeySaved": "Chiave OpenRouter personale salvata e attivata.",
      "toast.aiCleared": "Chiave AI disattivata.",
      "toast.testerNeedsKey": "Inserisci un codice di attivazione o una chiave OpenRouter in «Assistente AI (Opzionale)» per eseguire query Jev live.",
      "toast.takeoutMissingFile": "Seleziona prima il file .zip di Google Takeout o reviews.json.",
      "toast.takeoutImporting": "Importazione Takeout...",
      "toast.takeoutDone": "Importate {count} recensioni Google verificate! Filigrana demo rimossa.",
      "toast.goauthMissing": "Inserisci sia il Client ID OAuth che il Client Secret di Google.",
      "toast.goauthBusy": "Completa l'accesso nel browser...",
      "toast.goauthDone": "Sincronizzate {count} recensioni da Google Business Profile!",
      "toast.taApiMissing": "Inserisci sia la chiave API Tripadvisor Content sia l'URL/ID del negozio.",
      "toast.taApiBusy": "Recupero lingue da Tripadvisor...",
      "toast.taApiDone": "Sincronizzate {count} recensioni ufficiali Tripadvisor! Filigrana demo rimossa.",
      "toast.taFileMissing": "Seleziona un file di esportazione JSON o CSV di Tripadvisor.",
      "toast.taFileBusy": "Importazione archivio...",
      "toast.taFileDone": "Importate {count} recensioni Tripadvisor! Filigrana demo rimossa.",

      // Modal 1: Guide & real reviews
      "guide.eyebrowGoogle": "Google Maps — Configurazione proprietario",
      "guide.eyebrowTa": "Tripadvisor — Configurazione proprietario",
      "guide.title": "Seleziona negozio e carica le recensioni reali",
      "guide.closeAria": "Chiudi guida",
      "guide.calloutTitle": "Perché la modalità demo mostra una filigrana?",
      "guide.calloutBodyHtml":
        "Lo scraping pubblico di Google Maps e Tripadvisor è limitato e i normali widget pubblici restituiscono solo 5 recensioni di esempio. In <strong>modalità demo</strong>, MyBestReviews usa recensioni fittizie con una filigrana visibile così puoi provare i layout liberamente. Come <strong>proprietario verificato dell'attività</strong>, collega qui sotto le tue recensioni reali per rimuovere definitivamente la filigrana.",
      "guide.gA.badge": "Consigliato · Funziona subito in 2 minuti",
      "guide.gA.title": "Opzione A: Esportazione ufficiale Google Takeout (.zip o reviews.json)",
      "guide.gA.descHtml":
        "Ogni proprietario verificato di un Profilo dell'attività Google può esportare subito e gratuitamente <strong>tutte</strong> le recensioni storiche, senza attendere l'approvazione delle quote Google Cloud API.",
      "guide.gA.step1Html":
        "Accedi a <a href=\"https://takeout.google.com/\" target=\"_blank\" rel=\"noopener\">takeout.google.com</a> con l'account Google proprietario dell'attività.",
      "guide.gA.step2Html":
        "Clicca <strong>Deseleziona tutto</strong>, scorri verso il basso e seleziona solo <strong>Profilo dell'attività Google</strong> (Google Business Profile).",
      "guide.gA.step3Html":
        "Clicca <strong>Passaggio successivo → Crea esportazione</strong> e scarica il file <code>.zip</code> quando è pronto.",
      "guide.gA.step4Html":
        "Seleziona quel file <code>.zip</code> (o il file <code>reviews.json</code> estratto) qui sotto!",
      "guide.gA.storeLabel": "Nome negozio sul poster (sovrascrittura opzionale)",
      "guide.gA.storePlaceholder": "Rilevato automaticamente da Google Takeout",
      "guide.gA.qrLabel": "Link QR \"Scrivi una recensione\" (dal Profilo dell'attività Google → Richiedi recensioni)",
      "guide.gA.readQrLabel": "Link QR \"Leggi le recensioni\" (link della tua pagina Google Maps, opzionale)",
      "guide.gA.fileLabelHtml": "Seleziona <code>.zip</code> Google Takeout o <code>reviews.json</code>",
      "guide.gA.submit": "Importa Google Takeout ufficiale ed esci dalla demo",
      "guide.gB.badge": "Avanzato · Sincronizzazione API diretta",
      "guide.gB.title": "Opzione B: API OAuth 2.0 Google Business Profile",
      "guide.gB.descHtml":
        "Collegati direttamente all'endpoint <code>accounts.locations.reviews.list</code> di Google per aggiornare le recensioni in un clic.",
      "guide.gB.accordionSummary": "Come richiedere l'approvazione della quota Google Business Profile API",
      "guide.gB.li1Html": "Il tuo Profilo dell'attività Google deve essere verificato da <strong>oltre 60 giorni</strong> e indicare un sito web.",
      "guide.gB.li2Html":
        "Crea un progetto nella <a href=\"https://console.cloud.google.com/\" target=\"_blank\" rel=\"noopener\">Google Cloud Console</a> (i nuovi progetti partono con quota <code>0 QPM</code>).",
      "guide.gB.li3Html":
        "Invia il modulo <em>Business Profile API Access Request</em> di Google con il numero del progetto Cloud.",
      "guide.gB.li4Html":
        "Dopo l'approvazione, abilita <em>My Business Account Management API</em> e <em>Business Information API</em>, crea un <strong>ID client OAuth 2.0 per desktop</strong> e inseriscilo qui sotto.",
      "guide.gB.cidLabel": "Client ID OAuth desktop",
      "guide.gB.secretLabel": "Client Secret OAuth",
      "guide.gB.submit": "Accedi con Google e sincronizza tutto",
      "guide.taA.badge": "API ufficiale self-service · Piano gratuito",
      "guide.taA.title": "Opzione A: Tripadvisor Content API (sincronizzazione multilingua)",
      "guide.taA.descHtml":
        "La Content API ufficiale gratuita di Tripadvisor rilascia subito la chiave (5.000 chiamate/mese) e restituisce voto a bolle in tempo reale, totale recensioni e fino a <strong>5 recensioni ufficiali per lingua</strong> (es. 5 inglese + 5 italiano + 5 francese + 5 tedesco + 5 spagnolo).",
      "guide.taA.step1Html":
        "Crea una chiave sviluppatore gratuita su <a href=\"https://www.tripadvisor.com/developers\" target=\"_blank\" rel=\"noopener\">tripadvisor.com/developers</a>.",
      "guide.taA.step2Html":
        "Incolla la chiave API e l'URL Tripadvisor del tuo locale (contenente <code>-d1234567-</code>) qui sotto.",
      "guide.taA.keyLabel": "Chiave API Tripadvisor Content",
      "guide.taA.keyPlaceholder": "Incolla la chiave API Tripadvisor",
      "guide.taA.locLabel": "URL Tripadvisor del locale o ID numerico",
      "guide.taA.submit": "Scarica recensioni ufficiali Tripadvisor ed esci dalla demo",
      "guide.taB.badge": "Archivio storico completo",
      "guide.taB.title": "Opzione B: Importa archivio JSON o CSV in sola lettura",
      "guide.taB.desc":
        "Poiché l'API ufficiale Tripadvisor si ferma a 5 recensioni per lingua, puoi anche importare un'esportazione storica JSON o CSV più ampia dal Centro Gestione o da un archivio. Dopo l'importazione le recensioni restano in sola lettura.",
      "guide.taB.storeLabel": "Nome negozio sul poster",
      "guide.taB.storePlaceholder": "es. Osteria Belvedere",
      "guide.taB.qrLabel": "Link QR \"Scrivi una recensione\"",
      "guide.taB.readQrLabel": "Link QR \"Leggi le recensioni\" (pagina Tripadvisor del locale, opzionale)",
      "guide.taB.fileLabel": "Seleziona esportazione recensioni JSON o CSV",
      "guide.taB.submit": "Importa archivio ed esci dalla demo",

      // Modal 2: Store settings
      "store.title": "Impostazioni",
      "store.closeAria": "Chiudi impostazioni",
      "store.uiLangLabel": "Lingua interfaccia",
      "store.uiScaleLabel": "Dimensione interfaccia",
      "store.uiScale75": "Molto compatta (75% — Ideale per schermi piccoli)",
      "store.uiScale85": "Compatta (85%)",
      "store.uiScale100": "Standard (100%)",
      "store.uiScale115": "Grande (115%)",
      "store.uiScale130": "Molto grande (130%)",
      "store.uiScaleCaption": "Ridimensiona menu, pulsanti e pannelli per adattarsi a portatili piccoli o facilitare la lettura. Non modifica i PDF esportati.",
      "store.nameLabel": "Nome del negozio sul poster",
      "store.subtitleLabel": "Sopratitolo (a destra del logo piattaforma — opzionale)",
      "store.subtitlePlaceholder": "es. Museo della Cultura Contadina",
      "store.subscriptLabel": "Sottotitolo / Info aggiuntive (sotto il nome — opzionale)",
      "store.subscriptPlaceholder": "es. Via Roma 14 · Aperto tutti i giorni 9:00–20:00",
      "store.qrLabel": "URL diretto QR \"Lascia una recensione\"",
      "store.readQrLabel": "URL QR \"Leggi le recensioni\" (pagina Google Maps / Tripadvisor)",
      "store.qrCaption": "Codificati sia nei codici QR del poster principale sia nella scheda QR da banco stampabile separatamente.",
      "store.posterLocaleLabel": "Lingua etichette poster (titoli stampati, \"Basato su N recensioni\", invito QR, date)",
      "store.modeLabel": "Modalità sorgente dati",
      "store.modeDemo": "Modalità demo (Recensioni di esempio + filigrana)",
      "store.modeLiveReady": "Recensioni reali verificate ({count} caricate — Nessuna filigrana)",
      "store.modeLiveLocked": "Recensioni reali verificate (Importa prima le recensioni reali qui sotto)",
      "store.cancel": "Annulla",
      "store.save": "Salva impostazioni",

      // Inline poster hover editors
      "editTitle.heading": "Modifica intestazione negozio",
      "editTitle.hoverTitle": "Modifica sopratitolo, nome del negozio e sottotitolo",
      "editTitle.caption": "I campi vuoti recuperano spazio automaticamente; il testo su più righe adatta l'altezza dell'intestazione.",
      "editTitle.save": "Salva",
      "editQr.heading": "Modifica link codici QR",
      "editQr.hoverTitle": "Modifica link QR \"Lascia una recensione\"",
      "editReadQr.hoverTitle": "Modifica link QR \"Leggi le recensioni\"",
      "editQr.save": "Salva",

      // Modal 3: Activation
      "act.title": "Attivazione classifica recensioni AI",
      "act.closeAria": "Chiudi finestra attivazione",
      "act.bannerActive": "✓ Classifica AI attiva ({label} · Modello: {model}).",
      "act.bannerWithSlots": "Inserisci il tuo codice di attivazione per sbloccare la classifica TypeSafe Jev ({model}).",
      "act.bannerNoSlots":
        "Inserisci il codice di attivazione (o espandi qui sotto per incollare una chiave API OpenRouter) per attivare Jev AI live.",
      "act.codeLabel": "Inserisci il codice di attivazione app / famiglia",
      "act.codePlaceholder": "es. NONNA-BAKERY-2026",
      "act.unlockBtn": "Attiva con codice",
      "act.personalSummary": "Oppure usa la tua chiave API OpenRouter personale",
      "act.personalLabelHtml": "Chiave API OpenRouter (<code>typesafe/jev-1.14</code>)",
      "act.savePersonalBtn": "Salva chiave personale",
      "act.openTester": "Apri tester query",
      "act.deactivate": "Disattiva / Blocca chiave",
      "act.close": "Chiudi",

      // Modal 4: Jev query tester
      "tester.eyebrow": "Area di test query (senza stato · non modifica le recensioni)",
      "tester.title": "Testa il rilevamento lingua e tutte le query decisionali Jev",
      "tester.closeAria": "Chiudi tester query",
      "tester.sourceGroupAria": "Sorgente testo di prova",
      "tester.modeCustom": "Incolla testo libero",
      "tester.modeReview": "Scegli recensione esistente",
      "tester.ratingLabel": "Voto",
      "tester.reviewPickerLabel": "Scegli una recensione di questo negozio",
      "tester.inputLabel": "Testo recensione da testare (incolla qualsiasi lingua o testo con \"(Translated by Google)\")",
      "tester.inputPlaceholder":
        "Incolla qui il testo di una recensione per testare il rilevamento lingua offline e tutte le query decisionali Jev...",
      "tester.offlinePrefix": "Rilevamento lingua offline:",
      "tester.langSummary": "{name} ({code}) · {words} parole",
      "tester.transFound": "Blocco di traduzione Google rilevato e separato automaticamente",
      "tester.transNone": "Solo testo originale",
      "tester.specialtyPlaceholder": "Domanda boost specialità opzionale (es. cita pasta fatta a mano o gelato al pistacchio)",
      "tester.specialtyAria": "Domanda opzionale di boost specialità da testare",
      "tester.runBtn": "Esegui tutte le query Jev",
      "tester.runBusy": "Esecuzione di tutte le query...",
      "tester.presetBest": "Scritta meglio in assoluto",
      "tester.presetShort": "Breve ed efficace",
      "tester.presetDetailed": "Racconto dettagliato",
      "tester.confBadge": "{score}% · {conf}% conf.",
      "tester.rawSummary": "Ispeziona richiesta System One e risposta OpenRouter JSON grezze",
      "tester.rawReq": "Payload richiesta",
      "tester.rawResp": "Risposta grezza",

      // Backend label translations
      "backend.sourceDemo": "Set di dati demo",
      "backend.sourceGbpApi": "API ufficiale Google Business Profile",
      "backend.sourceTakeout": "Esportazione ufficiale Google Takeout ({file})",
      "backend.sourceTaApi": "API ufficiale Tripadvisor Content (Sede #{id})",
      "backend.sourceTaFile": "Importazione archivio Tripadvisor ({file})",
      "backend.personalKeyLabel": "Chiave OpenRouter personale",
      "backend.langUnd": "Brevi",
      "backend.langOther": "Altro",
      "backend.defaultAiLabel": "Jev",
    },
  };

  function normalizeLang(raw) {
    if (!raw) return null;
    const primary = String(raw).trim().toLowerCase().split(/[-_]/)[0];
    return SUPPORTED_LANGS.includes(primary) ? primary : null;
  }

  function detectInitialLang() {
    const saved = normalizeLang(localStorage.getItem(STORAGE_KEY));
    if (saved) return saved;
    const navLangs = Array.isArray(navigator.languages) && navigator.languages.length > 0
      ? navigator.languages
      : [navigator.language || ""];
    for (const candidate of navLangs) {
      const normalized = normalizeLang(candidate);
      if (normalized) return normalized;
    }
    return "en";
  }

  let currentLang = detectInitialLang();
  const listeners = new Set();

  const DATE_FORMATTERS = {
    en: new Intl.DateTimeFormat("en-GB", {
      day: "numeric",
      month: "short",
      year: "numeric",
    }),
    it: new Intl.DateTimeFormat("it-IT", {
      day: "numeric",
      month: "short",
      year: "numeric",
    }),
  };
  const formattedDateCache = new Map();

  function interpolate(template, vars) {
    if (!vars || template.indexOf("{") === -1) return template;
    return template.replace(/\{(\w+)\}/g, (match, name) =>
      Object.prototype.hasOwnProperty.call(vars, name) && vars[name] !== undefined && vars[name] !== null
        ? String(vars[name])
        : match
    );
  }

  function t(key, vars) {
    const dict = DICTS[currentLang] || DICTS.en;
    const raw = Object.prototype.hasOwnProperty.call(dict, key)
      ? dict[key]
      : Object.prototype.hasOwnProperty.call(DICTS.en, key)
        ? DICTS.en[key]
        : key;
    return interpolate(raw, vars);
  }

  function applyDom(root = document) {
    if (root === document) {
      document.documentElement.lang = currentLang;
      document.title = t("doc.title");
    }

    for (const el of root.querySelectorAll("[data-i18n]")) {
      el.textContent = t(el.getAttribute("data-i18n"));
    }
    for (const el of root.querySelectorAll("[data-i18n-html]")) {
      el.innerHTML = t(el.getAttribute("data-i18n-html"));
    }
    for (const el of root.querySelectorAll("[data-i18n-placeholder]")) {
      el.setAttribute("placeholder", t(el.getAttribute("data-i18n-placeholder")));
    }
    for (const el of root.querySelectorAll("[data-i18n-title]")) {
      el.setAttribute("title", t(el.getAttribute("data-i18n-title")));
    }
    for (const el of root.querySelectorAll("[data-i18n-aria-label]")) {
      el.setAttribute("aria-label", t(el.getAttribute("data-i18n-aria-label")));
    }

    for (const btn of root.querySelectorAll(".ui-lang-btn[data-ui-lang]")) {
      btn.setAttribute(
        "aria-pressed",
        btn.getAttribute("data-ui-lang") === currentLang ? "true" : "false"
      );
    }
  }

  function getLang() {
    return currentLang;
  }

  function setLang(nextLang) {
    const normalized = normalizeLang(nextLang);
    if (!normalized) return;
    currentLang = normalized;
    localStorage.setItem(STORAGE_KEY, currentLang);
    applyDom(document);
    for (const fn of listeners) {
      fn(currentLang);
    }
  }

  function onChange(fn) {
    listeners.add(fn);
    return () => listeners.delete(fn);
  }

  function formatDate(iso, fallback) {
    if (iso && iso.length >= 10) {
      const cacheKey = `${currentLang}|${iso}`;
      const cached = formattedDateCache.get(cacheKey);
      if (cached !== undefined) {
        return cached;
      }
      const d = new Date(iso);
      if (!Number.isNaN(d.getTime())) {
        const formatter = DATE_FORMATTERS[currentLang] || DATE_FORMATTERS.en;
        const out = formatter.format(d);
        if (formattedDateCache.size > 8192) {
          formattedDateCache.clear();
        }
        formattedDateCache.set(cacheKey, out);
        return out;
      }
    }
    return fallback || iso || "";
  }

  function formatLangName(code, fallbackName) {
    if (code === "und") return t("backend.langUnd");
    if (fallbackName === "Other") return t("backend.langOther");
    return fallbackName || String(code || "").toUpperCase();
  }

  function formatSourceLabel(raw) {
    if (!raw) return "";
    if (raw === "Demo Sample Dataset") return t("backend.sourceDemo");
    if (raw === "Google Business Profile Official API") return t("backend.sourceGbpApi");

    let m = raw.match(/^Google Takeout Official Export \((.+)\)$/);
    if (m) return t("backend.sourceTakeout", { file: m[1] });

    m = raw.match(/^Tripadvisor Official Content API \(Location #(.+)\)$/);
    if (m) return t("backend.sourceTaApi", { id: m[1] });

    m = raw.match(/^Tripadvisor Archive Import \((.+)\)$/);
    if (m) return t("backend.sourceTaFile", { file: m[1] });

    return raw;
  }

  function formatActivationLabel(raw) {
    if (!raw) return t("backend.defaultAiLabel");
    if (raw === "Personal OpenRouter Key") return t("backend.personalKeyLabel");
    return raw;
  }

  function formatOverflowWarning(fitReport) {
    if (fitReport && typeof fitReport.overflow_pt === "number" && fitReport.overflow_pt > 0) {
      return t("fit.overflow", { overflow: fitReport.overflow_pt.toFixed(0) });
    }
    return t("fit.overflowGeneric");
  }

  window.MBR_I18N = {
    SUPPORTED_LANGS,
    getLang,
    setLang,
    t,
    applyDom,
    onChange,
    formatDate,
    formatLangName,
    formatSourceLabel,
    formatActivationLabel,
    formatOverflowWarning,
  };
})();
