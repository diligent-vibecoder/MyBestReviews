(function () {
  "use strict";

  const {
    t,
    getLang,
    setLang,
    applyDom,
    onChange,
    formatDate,
    formatLangName,
    formatSourceLabel,
    formatActivationLabel,
    formatOverflowWarning,
  } = window.MBR_I18N;

  const UI_SCALE_STORAGE_KEY = "mbr_ui_scale";
  const ALLOWED_UI_SCALES = [0.75, 0.85, 1, 1.15, 1.3];
  const CANDIDATE_BATCH_SIZE = 60;

  const CLIENT_LANG_NAMES = {
    en: "English",
    it: "Italiano",
    fr: "Français",
    de: "Deutsch",
    es: "Español",
    pt: "Português",
    nl: "Nederlands",
    pl: "Polski",
    el: "Ελληνικά",
    ja: "日本語",
    zh: "中文",
    ko: "한국어",
    ru: "Русский",
    ar: "العربية",
    sv: "Svenska",
    da: "Dansk",
    fi: "Suomi",
    no: "Norsk",
    cs: "Čeština",
    hu: "Magyar",
    ro: "Română",
    tr: "Türkçe",
    uk: "Українська",
    he: "עברית",
    bg: "Български",
    lt: "Lietuvių",
    lv: "Latviešu",
    et: "Eesti",
    id: "Indonesia",
    th: "ไทย",
    und: "Short",
  };

  const state = {
    platform: localStorage.getItem("mbr_active_platform") === "tripadvisor" ? "tripadvisor" : "google_maps",
    activeTabIdByPlatform: {},
    previewMode: "main_poster", // "main_poster" | "qr_card"
    workspace: null,
    allReviews: [],
    allReviewsSummary: [],
    toastTimer: null,
    testerMode: "custom", // "custom" | "review"
    lastTesterResult: null,
    expandedReviewIds: new Set(),
    reviewById: new Map(),
    candidateCardCache: new Map(),
    candidateCacheKey: "",
    candidateEntries: [],
    candidateRenderCursor: 0,
    currentSelectedOrderMap: new Map(),
    currentShowAiBadges: false,
    lastPillsSignature: "",
    lastMountedPreviewKey: "",
    filterPersistTimer: null,
    pendingPersistPayload: null,
    tabMutationSeq: 0,
    truncationRafId: 0,
    truncationDirtySelected: false,
    truncationDirtyCandidate: false,
    leftPaneWidth: 0,
    sheetScale: 1,
    uiScale: 1,
    uiScaleBeforeModal: null,
    expandZoom: "fit", // "fit" | number multiplier (0.5 .. 2.5)
    lastExportDir: null,
    qrExportMode: "leave", // "read" | "leave" | "both"
    qrExportShape: "portrait", // "portrait" | "landscape" | "square"
  };

  function normalizeUiScale(raw) {
    const n = Number(raw);
    if (!Number.isFinite(n)) return 1;
    let closest = 1;
    let bestDist = Infinity;
    for (const opt of ALLOWED_UI_SCALES) {
      const d = Math.abs(opt - n);
      if (d < bestDist) {
        bestDist = d;
        closest = opt;
      }
    }
    return closest;
  }

  function getSavedUiScale() {
    try {
      return normalizeUiScale(localStorage.getItem(UI_SCALE_STORAGE_KEY));
    } catch (_e) {
      return 1;
    }
  }

  function applyUiScale(scale, persist = true) {
    const clean = normalizeUiScale(scale);
    state.uiScale = clean;
    document.documentElement.style.setProperty("--ui-scale", String(clean));
    if (persist) {
      try {
        localStorage.setItem(UI_SCALE_STORAGE_KEY, String(clean));
      } catch (_e) {
        // Ignore storage restrictions
      }
    }
    requestAnimationFrame(() => {
      fitPreviewSvgToStage();
      const expandDlg = document.getElementById("dialog-preview-expand");
      if (expandDlg && expandDlg.open) {
        fitExpandedPreviewSvg();
      }
    });
  }

  const flagPrototypeCache = new Map();

  function buildFlagSvgInnerMarkup(code) {
    let art = "";
    switch (code) {
      case "en":
        art =
          '<rect width="18" height="12" fill="#012169"/>' +
          '<path d="M0,0 L18,12 M18,0 L0,12" stroke="#FFFFFF" stroke-width="2.4"/>' +
          '<path d="M0,0 L18,12 M18,0 L0,12" stroke="#C8102E" stroke-width="1.1"/>' +
          '<path d="M9,0 V12 M0,6 H18" stroke="#FFFFFF" stroke-width="3.8"/>' +
          '<path d="M9,0 V12 M0,6 H18" stroke="#C8102E" stroke-width="2.2"/>';
        break;
      case "it":
        art =
          '<rect x="0" y="0" width="6" height="12" fill="#009246"/>' +
          '<rect x="6" y="0" width="6" height="12" fill="#FFFFFF"/>' +
          '<rect x="12" y="0" width="6" height="12" fill="#CE2B37"/>';
        break;
      case "fr":
        art =
          '<rect x="0" y="0" width="6" height="12" fill="#002395"/>' +
          '<rect x="6" y="0" width="6" height="12" fill="#FFFFFF"/>' +
          '<rect x="12" y="0" width="6" height="12" fill="#ED2939"/>';
        break;
      case "de":
        art =
          '<rect x="0" y="0" width="18" height="4" fill="#111827"/>' +
          '<rect x="0" y="4" width="18" height="4" fill="#DD0000"/>' +
          '<rect x="0" y="8" width="18" height="4" fill="#FFCE00"/>';
        break;
      case "es":
        art =
          '<rect width="18" height="12" fill="#AA151B"/>' +
          '<rect x="0" y="3" width="18" height="6" fill="#F1BF00"/>' +
          '<rect x="4.2" y="4.6" width="1.8" height="2.8" rx="0.6" fill="#AA151B"/>';
        break;
      case "pt":
        art =
          '<rect x="0" y="0" width="7" height="12" fill="#006600"/>' +
          '<rect x="7" y="0" width="11" height="12" fill="#FF0000"/>' +
          '<circle cx="7" cy="6" r="2.2" fill="#FFCC00"/>' +
          '<circle cx="7" cy="6" r="1.1" fill="#FFFFFF"/>';
        break;
      case "nl":
        art =
          '<rect x="0" y="0" width="18" height="4" fill="#AE1C28"/>' +
          '<rect x="0" y="4" width="18" height="4" fill="#FFFFFF"/>' +
          '<rect x="0" y="8" width="18" height="4" fill="#21468B"/>';
        break;
      case "pl":
        art =
          '<rect x="0" y="0" width="18" height="6" fill="#FFFFFF"/>' +
          '<rect x="0" y="6" width="18" height="6" fill="#DC143C"/>';
        break;
      case "el":
        art =
          '<rect width="18" height="12" fill="#0D5EAF"/>' +
          '<path d="M0,2.67 H18 M0,5.33 H18 M0,8.0 H18 M0,10.67 H18" stroke="#FFFFFF" stroke-width="1.33"/>' +
          '<rect width="6.7" height="6.7" fill="#0D5EAF"/>' +
          '<path d="M3.35,0 V6.7 M0,3.35 H6.7" stroke="#FFFFFF" stroke-width="1.35"/>';
        break;
      case "ja":
        art =
          '<rect width="18" height="12" fill="#FFFFFF"/>' +
          '<circle cx="9" cy="6" r="3.4" fill="#BC002D"/>';
        break;
      case "zh":
        art =
          '<rect width="18" height="12" fill="#DE2910"/>' +
          '<circle cx="4.2" cy="4.0" r="1.7" fill="#FFDE00"/>' +
          '<circle cx="7.4" cy="1.9" r="0.6" fill="#FFDE00"/>' +
          '<circle cx="8.5" cy="3.4" r="0.6" fill="#FFDE00"/>' +
          '<circle cx="8.3" cy="5.2" r="0.6" fill="#FFDE00"/>' +
          '<circle cx="7.1" cy="6.5" r="0.6" fill="#FFDE00"/>';
        break;
      case "ko":
        art =
          '<rect width="18" height="12" fill="#FFFFFF"/>' +
          '<circle cx="9" cy="6" r="3.0" fill="#CD2E3A"/>' +
          '<path d="M6,6 A3,3 0 0,0 12,6 A1.5,1.5 0 0,1 9,6 A1.5,1.5 0 0,0 6,6 Z" fill="#0047A0"/>';
        break;
      case "ru":
        art =
          '<rect x="0" y="0" width="18" height="4" fill="#FFFFFF"/>' +
          '<rect x="0" y="4" width="18" height="4" fill="#0039A6"/>' +
          '<rect x="0" y="8" width="18" height="4" fill="#D52B1E"/>';
        break;
      case "ar":
        art =
          '<rect width="18" height="12" fill="#006C35"/>' +
          '<rect x="3.5" y="8.2" width="11" height="1.2" rx="0.6" fill="#FFFFFF"/>' +
          '<text x="9" y="6.8" text-anchor="middle" font-family="Inter, sans-serif" font-weight="700" font-size="4.8" fill="#FFFFFF">AR</text>';
        break;
      case "sv":
        art =
          '<rect width="18" height="12" fill="#006AA7"/>' +
          '<path d="M6.5,0 V12 M0,6 H18" stroke="#FECC02" stroke-width="2.4"/>';
        break;
      case "da":
        art =
          '<rect width="18" height="12" fill="#C8102E"/>' +
          '<path d="M6.5,0 V12 M0,6 H18" stroke="#FFFFFF" stroke-width="2.2"/>';
        break;
      case "fi":
        art =
          '<rect width="18" height="12" fill="#FFFFFF"/>' +
          '<path d="M6.5,0 V12 M0,6 H18" stroke="#003580" stroke-width="2.5"/>';
        break;
      case "no":
        art =
          '<rect width="18" height="12" fill="#BA0C2F"/>' +
          '<path d="M6.5,0 V12 M0,6 H18" stroke="#FFFFFF" stroke-width="3.0"/>' +
          '<path d="M6.5,0 V12 M0,6 H18" stroke="#00205B" stroke-width="1.5"/>';
        break;
      case "cs":
        art =
          '<rect x="0" y="0" width="18" height="6" fill="#FFFFFF"/>' +
          '<rect x="0" y="6" width="18" height="6" fill="#D7141A"/>' +
          '<polygon points="0,0 9,6 0,12" fill="#11457E"/>';
        break;
      case "hu":
        art =
          '<rect x="0" y="0" width="18" height="4" fill="#CE2939"/>' +
          '<rect x="0" y="4" width="18" height="4" fill="#FFFFFF"/>' +
          '<rect x="0" y="8" width="18" height="4" fill="#477050"/>';
        break;
      case "ro":
        art =
          '<rect x="0" y="0" width="6" height="12" fill="#002B7F"/>' +
          '<rect x="6" y="0" width="6" height="12" fill="#FCD116"/>' +
          '<rect x="12" y="0" width="6" height="12" fill="#CE1126"/>';
        break;
      case "tr":
        art =
          '<rect width="18" height="12" fill="#E30A17"/>' +
          '<circle cx="7.4" cy="6" r="3.0" fill="#FFFFFF"/>' +
          '<circle cx="8.3" cy="6" r="2.4" fill="#E30A17"/>' +
          '<circle cx="11.3" cy="6" r="1.0" fill="#FFFFFF"/>';
        break;
      case "uk":
        art =
          '<rect x="0" y="0" width="18" height="6" fill="#0057B7"/>' +
          '<rect x="0" y="6" width="18" height="6" fill="#FFD700"/>';
        break;
      case "he":
        art =
          '<rect width="18" height="12" fill="#FFFFFF"/>' +
          '<rect x="0" y="1.4" width="18" height="1.7" fill="#0038B8"/>' +
          '<rect x="0" y="8.9" width="18" height="1.7" fill="#0038B8"/>' +
          '<polygon points="9,3.8 11,7.2 7,7.2" fill="none" stroke="#0038B8" stroke-width="0.8"/>' +
          '<polygon points="9,8.2 11,4.8 7,4.8" fill="none" stroke="#0038B8" stroke-width="0.8"/>';
        break;
      case "bg":
        art =
          '<rect x="0" y="0" width="18" height="4" fill="#FFFFFF"/>' +
          '<rect x="0" y="4" width="18" height="4" fill="#00966E"/>' +
          '<rect x="0" y="8" width="18" height="4" fill="#D62612"/>';
        break;
      case "lt":
        art =
          '<rect x="0" y="0" width="18" height="4" fill="#FDB913"/>' +
          '<rect x="0" y="4" width="18" height="4" fill="#006A44"/>' +
          '<rect x="0" y="8" width="18" height="4" fill="#C1272D"/>';
        break;
      case "lv":
        art =
          '<rect width="18" height="12" fill="#9E3039"/>' +
          '<rect x="0" y="4.8" width="18" height="2.4" fill="#FFFFFF"/>';
        break;
      case "et":
        art =
          '<rect x="0" y="0" width="18" height="4" fill="#0072CE"/>' +
          '<rect x="0" y="4" width="18" height="4" fill="#111827"/>' +
          '<rect x="0" y="8" width="18" height="4" fill="#FFFFFF"/>';
        break;
      case "id":
        art =
          '<rect x="0" y="0" width="18" height="6" fill="#CE1126"/>' +
          '<rect x="0" y="6" width="18" height="6" fill="#FFFFFF"/>';
        break;
      case "th":
        art =
          '<rect width="18" height="12" fill="#A51931"/>' +
          '<rect x="0" y="2" width="18" height="8" fill="#F4F5F8"/>' +
          '<rect x="0" y="4" width="18" height="4" fill="#2D2A4A"/>';
        break;
      case "und":
        art = '<rect width="18" height="12" fill="#B8C2CC"/>';
        break;
      default: {
        const short = String(code || "?")
          .replace(/[^a-zA-Z]/g, "")
          .slice(0, 2)
          .toUpperCase();
        art =
          '<rect width="18" height="12" fill="#F1F5F9"/>' +
          `<text x="9" y="8.2" text-anchor="middle" font-family="Inter, sans-serif" font-weight="700" font-size="6.2" fill="#475569">${short}</text>`;
        break;
      }
    }
    return (
      art +
      '<rect x="0.35" y="0.35" width="17.3" height="11.3" rx="1.8" fill="none" stroke="#94A3B8" stroke-width="0.75"/>'
    );
  }

  function createLanguageFlagEl(langCode) {
    const code = String(langCode || "und").trim().toLowerCase() || "und";
    let proto = flagPrototypeCache.get(code);
    if (!proto) {
      proto = document.createElement("span");
      proto.className = "lang-flag-wrap";
      proto.dataset.lang = code;
      proto.setAttribute("aria-hidden", "true");
      proto.innerHTML = `<svg class="lang-flag-svg" viewBox="0 0 18 12" width="15" height="10" focusable="false">${buildFlagSvgInnerMarkup(code)}</svg>`;
      flagPrototypeCache.set(code, proto);
    }
    return proto.cloneNode(true);
  }

  // Fallback for browsers without native <dialog closedby="any"> support
  if (!("closedBy" in HTMLDialogElement.prototype)) {
    const isOutside = (e, dlg) => {
      const r = dlg.getBoundingClientRect();
      return e.clientX < r.left || e.clientX > r.right || e.clientY < r.top || e.clientY > r.bottom;
    };
    for (const dlg of document.querySelectorAll('dialog[closedby="any"]')) {
      let pressedOutside = false;
      dlg.addEventListener("pointerdown", (e) => {
        pressedOutside = e.target === dlg && isOutside(e, dlg);
      });
      dlg.addEventListener("pointerup", (e) => {
        if (pressedOutside && e.target === dlg && isOutside(e, dlg)) {
          dlg.close();
        }
      });
    }
  }

  async function apiCall(method, path, body) {
    const tauriInvoke =
      window.__TAURI__ &&
      window.__TAURI__.core &&
      typeof window.__TAURI__.core.invoke === "function"
        ? window.__TAURI__.core.invoke
        : null;

    if (tauriInvoke) {
      return await tauriInvoke("api_dispatch", {
        method,
        path,
        body: body === undefined ? null : body,
      });
    }

    const opts = {
      method,
      headers: { "Content-Type": "application/json" },
    };
    if (body !== undefined && method !== "GET") {
      opts.body = JSON.stringify(body);
    }
    const resp = await fetch(path, opts);
    const json = await resp.json().catch(() => ({}));
    if (!resp.ok) {
      throw new Error(json.detail || `Request failed (${resp.status})`);
    }
    return json;
  }

  function showToast(message, showOpenFolderBtn = false) {
    const banner = document.getElementById("toast-banner");
    const txt = document.getElementById("toast-text");
    const btnFolder = document.getElementById("btn-toast-open-folder");
    txt.textContent = message;
    btnFolder.hidden = !showOpenFolderBtn;
    banner.hidden = false;
    if (state.toastTimer) clearTimeout(state.toastTimer);
    state.toastTimer = setTimeout(() => {
      banner.hidden = true;
    }, 6500);
  }

  function applyPlatformTheme(platform) {
    document.documentElement.setAttribute("data-platform", platform);
    document
      .getElementById("btn-platform-google")
      .setAttribute("aria-pressed", platform === "google_maps" ? "true" : "false");
    document
      .getElementById("btn-platform-tripadvisor")
      .setAttribute("aria-pressed", platform === "tripadvisor" ? "true" : "false");
    document.getElementById("wrap-google-trans").hidden = platform !== "google_maps";
  }

  async function flushPendingFilterPersist() {
    if (state.filterPersistTimer) {
      clearTimeout(state.filterPersistTimer);
      state.filterPersistTimer = null;
    }
    const pending = state.pendingPersistPayload;
    if (!pending) return;
    state.pendingPersistPayload = null;
    try {
      await apiCall("PUT", "/api/tabs", {
        id: pending.tabId,
        filters: pending.filters,
        persist_only: true,
      });
    } catch (_err) {
      // Non-fatal background filter persistence
    }
  }

  function scheduleFilterPersist(tabId, filters) {
    state.pendingPersistPayload = { tabId, filters };
    // Keep matching tab snapshot in workspace.tabs in sync as well
    if (state.workspace && Array.isArray(state.workspace.tabs)) {
      const matchTab = state.workspace.tabs.find((tb) => tb.id === tabId);
      if (matchTab) {
        matchTab.filters = filters;
      }
    }
    if (state.filterPersistTimer) {
      clearTimeout(state.filterPersistTimer);
    }
    state.filterPersistTimer = setTimeout(() => {
      state.filterPersistTimer = null;
      flushPendingFilterPersist();
    }, 90);
  }

  function parseReviewDateMs(isoOrDate) {
    if (!isoOrDate) return null;
    const raw = String(isoOrDate).trim();
    if (!raw) return null;
    const fullTs = Date.parse(raw);
    if (!Number.isNaN(fullTs)) return fullTs;
    if (raw.length >= 10) {
      const ymd = Date.parse(`${raw.slice(0, 10)}T12:00:00Z`);
      if (!Number.isNaN(ymd)) return ymd;
    }
    return null;
  }

  function getCachedReviewDateMs(rev) {
    if (rev._parsedTsMs !== undefined) return rev._parsedTsMs;
    const ts = parseReviewDateMs(rev.published_at);
    rev._parsedTsMs = ts;
    return ts;
  }

  function computeCompositeScoreClient(rev, jev, rankingPreset, specialtyPrompt) {
    if (!jev) return null;
    const ratingFactor = Math.min(1, Math.max(0, ((Number(rev.rating) || 5) - 1) / 4));
    const wc = Number(rev.word_count) || 0;

    let base;
    if (rankingPreset === "short_punchy") {
      let lengthBonus;
      if (wc >= 10 && wc <= 42) {
        lengthBonus = 1.0;
      } else if (wc < 10) {
        lengthBonus = Math.min(1.0, Math.max(0.25, wc / 10));
      } else {
        lengthBonus = Math.min(1.0, Math.max(0.45, 1.0 - (wc - 42) / 110));
      }
      base =
        (0.4 * jev.clarity_score + 0.3 * jev.specificity_score + 0.3 * jev.warmth_score) *
        (0.72 + 0.28 * lengthBonus);
    } else if (rankingPreset === "detailed_stories") {
      const depthBonus = wc >= 28 ? 1.0 : Math.min(1.0, Math.max(0.3, wc / 28));
      base =
        (0.28 * jev.clarity_score + 0.47 * jev.specificity_score + 0.25 * jev.warmth_score) *
        (0.72 + 0.28 * depthBonus);
    } else {
      base = 0.35 * jev.clarity_score + 0.4 * jev.specificity_score + 0.25 * jev.warmth_score;
    }

    base = 0.88 * base + 0.12 * ratingFactor;

    const cleanSpec = String(specialtyPrompt || "").trim();
    if (
      cleanSpec &&
      jev.specialty_prompt === cleanSpec &&
      typeof jev.specialty_score === "number"
    ) {
      base = 0.78 * base + 0.22 * jev.specialty_score;
    }

    return Math.round(base * 1000) / 10;
  }

  function filterAndRankReviewsClient(items, filters) {
    const nowMs = Date.now();
    const DAY_MS = 86400000;
    const datePreset = filters.date_preset || "all";
    let cutoffAfter = null;
    let cutoffBefore = null;

    if (datePreset === "30d") {
      cutoffAfter = nowMs - 30 * DAY_MS;
    } else if (datePreset === "6m") {
      cutoffAfter = nowMs - 183 * DAY_MS;
    } else if (datePreset === "12m") {
      cutoffAfter = nowMs - 365 * DAY_MS;
    } else if (datePreset === "custom") {
      cutoffAfter = parseReviewDateMs(filters.date_from);
      const beforeBase = parseReviewDateMs(filters.date_to);
      cutoffBefore = beforeBase !== null ? beforeBase + DAY_MS : null;
    }

    const hideEmpty = filters.hide_empty_text !== false;
    const minRating = Number(filters.min_rating ?? 4);
    const activeLangs = Array.isArray(filters.languages) ? filters.languages : [];
    const langSet =
      activeLangs.length > 0
        ? new Set(activeLangs.map((l) => String(l || "").trim().toLowerCase()).filter(Boolean))
        : null;
    const hasDateFilter = cutoffAfter !== null || cutoffBefore !== null;
    const preset = filters.ranking_preset || "most_recent";
    const specPrompt = filters.specialty_prompt || "";

    const out = [];
    for (let i = 0; i < items.length; i++) {
      const src = items[i];
      if (hideEmpty && !(src.original_text || "").trim()) {
        continue;
      }
      if (src.rating + 1e-6 < minRating) {
        continue;
      }
      if (langSet && !langSet.has(String(src.detected_lang || "und").toLowerCase())) {
        continue;
      }
      if (hasDateFilter) {
        const ts = getCachedReviewDateMs(src);
        if (ts !== null) {
          if (cutoffAfter !== null && ts < cutoffAfter) continue;
          if (cutoffBefore !== null && ts > cutoffBefore) continue;
        }
      }
      src.composite_score = computeCompositeScoreClient(src, src.jev, preset, specPrompt);
      out.push(src);
    }

    if (preset === "most_recent") {
      out.sort((a, b) => {
        const ap = a.published_at || "";
        const bp = b.published_at || "";
        if (bp !== ap) return bp > ap ? 1 : -1;
        return b.id - a.id;
      });
    } else if (preset === "highest_rated") {
      out.sort((a, b) => {
        if (b.rating !== a.rating) return b.rating - a.rating;
        const ap = a.published_at || "";
        const bp = b.published_at || "";
        if (bp !== ap) return bp > ap ? 1 : -1;
        return b.id - a.id;
      });
    } else {
      out.sort((a, b) => {
        const sa = typeof a.composite_score === "number" ? a.composite_score : -1;
        const sb = typeof b.composite_score === "number" ? b.composite_score : -1;
        if (sb !== sa) return sb - sa;
        if (b.rating !== a.rating) return b.rating - a.rating;
        const ap = a.published_at || "";
        const bp = b.published_at || "";
        if (bp !== ap) return bp > ap ? 1 : -1;
        return 0;
      });
    }

    const totalsByLang = new Map();
    for (let i = 0; i < out.length; i++) {
      const code = out[i].detected_lang || "und";
      totalsByLang.set(code, (totalsByLang.get(code) || 0) + 1);
    }
    const seenByLang = new Map();
    for (let i = 0; i < out.length; i++) {
      const item = out[i];
      const code = item.detected_lang || "und";
      const rank = (seenByLang.get(code) || 0) + 1;
      seenByLang.set(code, rank);
      item.lang_rank = rank;
      item.lang_total = totalsByLang.get(code) || 1;
    }

    return out;
  }

  function recomputeLanguageCountsClient(items, existingCounts) {
    const knownNames = new Map();
    for (const lc of existingCounts || []) {
      if (lc && lc.code && lc.name) knownNames.set(lc.code, lc.name);
    }
    const tally = new Map();
    for (let i = 0; i < items.length; i++) {
      const r = items[i];
      if ((r.original_text || "").trim()) {
        const code = r.detected_lang || "und";
        tally.set(code, (tally.get(code) || 0) + 1);
      }
    }
    const counts = [];
    for (const [code, count] of tally.entries()) {
      counts.push({
        code,
        name: knownNames.get(code) || CLIENT_LANG_NAMES[code] || "Other",
        count,
      });
    }
    counts.sort((a, b) => b.count - a.count || (a.code < b.code ? -1 : a.code > b.code ? 1 : 0));
    return counts;
  }

  function applyFiltersLocally(nextFilters, persist = true) {
    if (!state.workspace || !state.workspace.active_tab) return;
    const prevPreset = state.workspace.active_tab.filters.ranking_preset || "most_recent";
    const nextPreset = nextFilters.ranking_preset || "most_recent";
    const prevSpec = state.workspace.active_tab.filters.specialty_prompt || "";
    const nextSpec = nextFilters.specialty_prompt || "";

    state.workspace.active_tab.filters = nextFilters;
    renderFilterControls(state.workspace.active_tab, state.workspace.language_counts);

    if (state.allReviews.length > 0) {
      const ranked = filterAndRankReviewsClient(state.allReviews, nextFilters);
      state.workspace.ranked_reviews = ranked;

      // Update composite scores on selected reviews only if AI preset or specialty changed
      const aiVisibilityChanged =
        isAiRankingPreset(prevPreset) !== isAiRankingPreset(nextPreset) ||
        (isAiRankingPreset(nextPreset) && (prevPreset !== nextPreset || prevSpec !== nextSpec));

      if (aiVisibilityChanged) {
        for (const sel of state.workspace.selected_reviews || []) {
          const r = sel.review || sel;
          sel.composite_score = computeCompositeScoreClient(r, sel.jev, nextPreset, nextSpec);
        }
        renderSelectedReviewsList(
          state.workspace.selected_reviews,
          state.workspace.active_tab
        );
      }

      renderCandidateReviewsList(
        ranked,
        state.workspace.active_tab,
        state.workspace.profile
      );

      if (persist) {
        scheduleFilterPersist(state.workspace.active_tab.id, nextFilters);
      }
    } else if (persist) {
      updateActiveTab({ filters: nextFilters });
    }
  }

  async function loadWorkspace(platformOverride, tabIdOverride) {
    await flushPendingFilterPersist();
    const reqSeq = ++state.tabMutationSeq;
    const isSamePlatform = !platformOverride || platformOverride === state.platform;
    if (platformOverride) {
      state.platform = platformOverride;
      localStorage.setItem("mbr_active_platform", state.platform);
    }
    applyPlatformTheme(state.platform);

    const rememberedTab =
      tabIdOverride !== undefined ? tabIdOverride : state.activeTabIdByPlatform[state.platform];
    let url = `/api/workspace?platform=${encodeURIComponent(state.platform)}`;
    if (rememberedTab) {
      url += `&tab_id=${encodeURIComponent(rememberedTab)}`;
    }
    if (isSamePlatform && tabIdOverride !== undefined && state.allReviews.length > 0) {
      url += "&skip_all_reviews=1";
    }

    try {
      const ws = await apiCall("GET", url);
      if (reqSeq !== state.tabMutationSeq) return;
      applyWorkspacePayload(ws);
    } catch (err) {
      showToast(t("toast.loadWorkspaceError", { err }));
    }
  }

  function applyWorkspacePayload(ws) {
    if (Array.isArray(ws.all_reviews)) {
      state.allReviews = ws.all_reviews.map((item) => {
        const flat = item.review ? { ...item.review, ...item } : item;
        return flat;
      });
      state.allReviewsSummary = Array.isArray(ws.all_reviews_summary)
        ? ws.all_reviews_summary
        : state.allReviews;
      // Full dataset refreshed (store switch, import, Jev scoring, etc.) -> reset card DOM cache
      state.candidateCardCache.clear();
      state.candidateCacheKey = "";
    } else {
      ws.all_reviews = state.allReviews;
      ws.all_reviews_summary = state.allReviewsSummary;
    }

    const nextCacheKey = `${state.platform}|${ws.profile?.mode || "demo"}|${getLang()}`;
    if (state.candidateCacheKey !== nextCacheKey) {
      state.candidateCardCache.clear();
      state.candidateCacheKey = nextCacheKey;
    }

    state.workspace = ws;
    if (ws.active_tab && ws.active_tab.id) {
      state.activeTabIdByPlatform[state.platform] = ws.active_tab.id;
    }

    state.reviewById.clear();
    for (const item of state.allReviews) {
      if (item && typeof item.id === "number") {
        state.reviewById.set(item.id, item);
      }
    }
    for (const item of ws.selected_reviews || []) {
      const r = item.review || item;
      if (r && typeof r.id === "number") state.reviewById.set(r.id, r);
    }
    for (const item of ws.ranked_reviews || []) {
      const r = item.review || item;
      if (r && typeof r.id === "number") state.reviewById.set(r.id, r);
    }

    renderHeaderStatus(ws.profile, ws.activation);
    renderSelectionTabs(ws.tabs, ws.active_tab);
    renderFilterControls(ws.active_tab, ws.language_counts);
    renderLayoutControls(ws.active_tab, ws.render.fit_report);
    renderReviewLists(ws.selected_reviews, ws.ranked_reviews, ws.active_tab, ws.profile);
    renderPreviewSvg(ws.render);
  }

  function isAiRankingPreset(preset) {
    return preset === "best_overall" || preset === "short_punchy" || preset === "detailed_stories";
  }

  function renderHeaderStatus(profile, activation) {
    const statusBtn = document.getElementById("btn-store-status");
    const statusLabel = document.getElementById("store-status-label");
    const isLive = profile.mode === "live";

    statusBtn.classList.toggle("demo", !isLive);
    statusBtn.classList.toggle("live", isLive);
    if (isLive) {
      statusLabel.textContent = t("header.liveStatusBadge", {
        store: profile.store_name,
        rating: profile.overall_rating.toFixed(1),
        count: profile.total_review_count,
      });
    } else {
      statusLabel.textContent = t("header.demoModeBadge", {
        store: profile.store_name,
      });
    }

    const aiLabel = document.getElementById("ai-status-label");
    aiLabel.textContent = activation.unlocked
      ? t("header.aiActive", { label: formatActivationLabel(activation.label) })
      : t("header.aiOptional");
  }

  function startInlineTabRename(tab, itemEl) {
    if (!itemEl || itemEl.dataset.renaming === "true") return;
    itemEl.dataset.renaming = "true";

    const wrap = document.createElement("div");
    wrap.className = "tab-inline-rename-wrap";

    const input = document.createElement("input");
    input.type = "text";
    input.className = "tab-inline-rename-input";
    input.value = tab.name;
    input.setAttribute("aria-label", t("tabs.renameInlineTitle"));
    input.size = Math.min(Math.max(tab.name.length + 2, 12), 28);

    wrap.appendChild(input);
    itemEl.replaceChildren(wrap);
    input.focus();
    input.select();

    let settled = false;
    const finish = async (save) => {
      if (settled) return;
      settled = true;
      const nextName = input.value.trim();
      if (save && nextName && nextName !== tab.name) {
        try {
          await flushPendingFilterPersist();
          const ws = await apiCall("PUT", "/api/tabs", {
            id: tab.id,
            name: nextName,
            skip_all_reviews: state.allReviews.length > 0,
          });
          applyWorkspacePayload(ws);
          return;
        } catch (err) {
          showToast(t("toast.updateFailed", { err }));
        }
      }
      if (state.workspace) {
        renderSelectionTabs(state.workspace.tabs, state.workspace.active_tab);
      }
    };

    input.addEventListener("keydown", (e) => {
      if (e.key === "Enter") {
        e.preventDefault();
        finish(true);
      } else if (e.key === "Escape") {
        e.preventDefault();
        finish(false);
      }
    });
    input.addEventListener("blur", () => finish(true));
  }

  async function createNewSelectionTab() {
    const baseName = t("tabs.promptNewDefault");
    const existingNames = new Set(
      (state.workspace?.tabs || []).map((tb) => (tb.name || "").trim().toLowerCase())
    );
    let chosenName = baseName;
    let suffix = 2;
    while (existingNames.has(chosenName.toLowerCase())) {
      chosenName = `${baseName} ${suffix}`;
      suffix += 1;
    }

    try {
      await flushPendingFilterPersist();
      const ws = await apiCall("POST", "/api/tabs", {
        platform: state.platform,
        name: chosenName,
      });
      applyWorkspacePayload(ws);
      const createdTab = ws.active_tab;
      const itemEl = document.querySelector(
        `.selection-tab-item[data-tab-id="${createdTab.id}"]`
      );
      if (itemEl) {
        itemEl.scrollIntoView({ behavior: "smooth", inline: "nearest", block: "nearest" });
        startInlineTabRename(createdTab, itemEl);
      }
    } catch (err) {
      showToast(t("toast.tabCreateFailed", { err }));
    }
  }

  function renderSelectionTabs(tabs, activeTab) {
    const listEl = document.getElementById("selection-tablist");
    listEl.replaceChildren();

    for (const tab of tabs) {
      const isSelected = tab.id === activeTab.id;
      const item = document.createElement("div");
      item.className = "selection-tab-item";
      item.dataset.tabId = String(tab.id);
      item.dataset.selected = isSelected ? "true" : "false";

      const btn = document.createElement("button");
      btn.type = "button";
      btn.role = "tab";
      btn.className = "selection-tab-btn";
      btn.setAttribute("aria-selected", isSelected ? "true" : "false");

      const nameSpan = document.createElement("span");
      nameSpan.className = "tab-name-label";
      nameSpan.textContent = tab.name;
      nameSpan.addEventListener("dblclick", (e) => {
        e.stopPropagation();
        startInlineTabRename(tab, item);
      });

      const countChip = document.createElement("span");
      countChip.className = "tab-count-chip";
      countChip.textContent = String(tab.selected_review_ids.length);

      btn.append(nameSpan, countChip);
      btn.addEventListener("click", () => {
        if (!isSelected) {
          loadWorkspace(state.platform, tab.id);
        }
      });

      const renameBtn = document.createElement("button");
      renameBtn.type = "button";
      renameBtn.className = "tab-rename-btn";
      renameBtn.title = t("tabs.renameInlineTitle");
      renameBtn.setAttribute("aria-label", t("tabs.renameInlineTitle"));
      renameBtn.innerHTML =
        '<svg viewBox="0 0 16 16" width="11" height="11" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M11.5 2.5a1.4 1.4 0 0 1 2 2L5.2 12.8 2 13.8l1-3.2 8.5-8.1Z"/></svg>';
      renameBtn.addEventListener("click", (e) => {
        e.stopPropagation();
        startInlineTabRename(tab, item);
      });

      item.append(btn, renameBtn);
      listEl.appendChild(item);

      if (isSelected) {
        queueMicrotask(() => {
          item.scrollIntoView({ block: "nearest", inline: "nearest" });
        });
      }
    }

    const addBtn = document.createElement("button");
    addBtn.type = "button";
    addBtn.className = "selection-tab-add-btn";
    addBtn.id = "btn-add-tab-inline";
    addBtn.textContent = "+";
    addBtn.title = t("tabs.addTitle");
    addBtn.setAttribute("aria-label", t("tabs.addTitle"));
    addBtn.addEventListener("click", createNewSelectionTab);
    listEl.appendChild(addBtn);

    document.getElementById("btn-delete-tab").disabled = tabs.length <= 1;
  }

  function updateRunJevButtonLabel(filters, languageCounts) {
    const runBtn = document.getElementById("btn-run-jev");
    if (!runBtn || runBtn.disabled) return;
    if (filters.languages && filters.languages.length === 1) {
      const match = languageCounts.find((lc) => lc.code === filters.languages[0]);
      const lbl = match
        ? `${formatLangName(match.code, match.name)} (${match.count})`
        : filters.languages[0].toUpperCase();
      runBtn.textContent = t("filters.runJevLang", { lang: lbl });
    } else if (filters.languages && filters.languages.length > 1) {
      const codes = filters.languages.map((c) => c.toUpperCase()).join(" + ");
      runBtn.textContent = t("filters.runJevLang", { lang: codes });
    } else {
      runBtn.textContent = t("filters.runJevAll");
    }
  }

  function renderFilterControls(activeTab, languageCounts) {
    const f = activeTab.filters;
    const pillsRow = document.getElementById("lang-pills-row");
    const activeSet = new Set(Array.isArray(f.languages) ? f.languages : []);
    const allSelected = activeSet.size === 0;

    const pillsSig = `${getLang()}|${languageCounts.map((lc) => `${lc.code}:${lc.count}`).join(",")}`;
    if (
      state.lastPillsSignature === pillsSig &&
      pillsRow.childElementCount === languageCounts.length + 1
    ) {
      // Update pressed states in-place (zero DOM destruction, preserves focus & rapid click responsiveness)
      for (const btn of pillsRow.children) {
        const code = btn.dataset.langCode || "";
        const isPressed = code === "" ? allSelected : activeSet.has(code);
        btn.setAttribute("aria-pressed", isPressed ? "true" : "false");
      }
    } else {
      state.lastPillsSignature = pillsSig;
      const frag = document.createDocumentFragment();
      const totalCount = languageCounts.reduce((acc, item) => acc + item.count, 0);

      const allBtn = document.createElement("button");
      allBtn.type = "button";
      allBtn.className = "lang-pill";
      allBtn.dataset.langCode = "";
      allBtn.setAttribute("aria-pressed", allSelected ? "true" : "false");
      allBtn.textContent = t("filters.allMixed", { count: totalCount });
      frag.appendChild(allBtn);

      for (const lc of languageCounts) {
        const active = activeSet.has(lc.code);
        const pill = document.createElement("button");
        pill.type = "button";
        pill.className = "lang-pill";
        pill.dataset.langCode = lc.code;
        pill.setAttribute("aria-pressed", active ? "true" : "false");
        if (lc.code) {
          pill.appendChild(createLanguageFlagEl(lc.code));
        }
        const txtSpan = document.createElement("span");
        txtSpan.textContent = `${formatLangName(lc.code, lc.name)} (${lc.count})`;
        pill.appendChild(txtSpan);
        frag.appendChild(pill);
      }
      pillsRow.replaceChildren(frag);
    }

    const minSelect = document.getElementById("select-min-rating");
    const minVal = String(Math.floor(f.min_rating || 4));
    if (minSelect.value !== minVal) minSelect.value = minVal;

    const dateSelect = document.getElementById("select-date-preset");
    const dateVal = f.date_preset || "all";
    if (dateSelect.value !== dateVal) dateSelect.value = dateVal;
    document.getElementById("custom-dates-row").hidden = dateVal !== "custom";

    const fromInput = document.getElementById("input-date-from");
    const fromVal = f.date_from || "";
    if (fromInput.value !== fromVal) fromInput.value = fromVal;

    const toInput = document.getElementById("input-date-to");
    const toVal = f.date_to || "";
    if (toInput.value !== toVal) toInput.value = toVal;

    const activePreset = f.ranking_preset || "most_recent";
    const presetSelect = document.getElementById("select-ranking-preset");
    if (presetSelect.value !== activePreset) presetSelect.value = activePreset;

    const specInput = document.getElementById("input-specialty-prompt");
    const specVal = f.specialty_prompt || "";
    if (document.activeElement !== specInput && specInput.value !== specVal) {
      specInput.value = specVal;
    }

    updateRunJevButtonLabel(f, languageCounts);
    if (isAiRankingPreset(activePreset)) {
      document.getElementById("details-ai-panel").open = true;
    }
  }

  function renderLayoutControls(activeTab, fitReport) {
    const l = activeTab.layout;
    document.getElementById("select-template").value = l.template || "classic_grid";
    document.getElementById("select-page-format").value = l.page_format || "a4";
    document.getElementById("select-orientation").value = l.orientation || "portrait";
    document.getElementById("select-header-size").value = l.header_size || "standard";

    const isAutoFit = l.font_mode !== "manual";
    const autoCheck = document.getElementById("check-auto-fit");
    const fontSlider = document.getElementById("range-font-pt");
    const fontReadout = document.getElementById("font-pt-readout");

    autoCheck.checked = isAutoFit;
    const effectivePt = isAutoFit ? fitReport.effective_font_pt : l.manual_font_pt;
    fontSlider.value = String(effectivePt);
    fontReadout.textContent = `${Number(effectivePt).toFixed(1)} pt`;

    document.getElementById("check-show-qr").checked = Boolean(l.show_qr_on_main);
    document.getElementById("check-show-read-qr").checked = Boolean(l.show_read_qr_on_main);
    document.getElementById("check-show-flags").checked = l.show_language_flags !== false;
    document.getElementById("check-owner-replies").checked = Boolean(l.show_owner_replies);
    document.getElementById("check-google-trans").checked = Boolean(l.use_google_translation);

    const fitPill = document.getElementById("fit-status-pill");
    const fitText = document.getElementById("fit-status-text");
    if (fitReport.fits_on_single_page) {
      fitPill.className = "fit-status-pill ok";
      fitText.textContent = t("fit.ok", {
        cols: fitReport.columns_used,
        pt: fitReport.effective_font_pt.toFixed(1),
      });
    } else {
      fitPill.className = "fit-status-pill warn";
      fitText.textContent = formatOverflowWarning(fitReport);
    }
  }

  const langSelectPrototypeByUiLang = new Map();

  function getLangTagOptions() {
    return [
      ["en", "EN"],
      ["it", "IT"],
      ["fr", "FR"],
      ["de", "DE"],
      ["es", "ES"],
      ["pt", "PT"],
      ["nl", "NL"],
      ["und", t("review.langUnd")],
    ];
  }

  function createLangTagSelectEl(detectedLang, authorName) {
    const uiLang = getLang();
    let proto = langSelectPrototypeByUiLang.get(uiLang);
    if (!proto) {
      proto = document.createElement("select");
      proto.className = "lang-tag-select";
      for (const [code, label] of getLangTagOptions()) {
        const opt = document.createElement("option");
        opt.value = code;
        opt.textContent = label;
        proto.appendChild(opt);
      }
      langSelectPrototypeByUiLang.set(uiLang, proto);
    }
    const sel = proto.cloneNode(true);
    sel.setAttribute("aria-label", t("review.langTagAria", { author: authorName }));
    const cleanCode = detectedLang || "und";
    sel.value = cleanCode;
    if (sel.value !== cleanCode && cleanCode) {
      const opt = document.createElement("option");
      opt.value = cleanCode;
      opt.textContent = cleanCode.toUpperCase();
      opt.selected = true;
      sel.appendChild(opt);
    }
    return sel;
  }

  async function handleReviewLangTagChange(reviewId, nextLangRaw) {
    if (!state.workspace || !state.workspace.active_tab) return;
    const nextLang = String(nextLangRaw || "und").trim().toLowerCase() || "und";
    const tabId = state.workspace.active_tab.id;
    const isOnPoster = state.workspace.active_tab.selected_review_ids.includes(reviewId);

    // Instant optimistic update on local dataset so filtering & badges respond in < 1 ms
    let prevLang = null;
    for (const item of state.allReviews) {
      if (item.id === reviewId) {
        prevLang = item.detected_lang;
        item.detected_lang = nextLang;
        item.lang_overridden = true;
      }
    }
    const byId = state.reviewById.get(reviewId);
    if (byId) {
      if (prevLang === null) prevLang = byId.detected_lang;
      byId.detected_lang = nextLang;
      byId.lang_overridden = true;
    }
    for (const sel of state.workspace.selected_reviews || []) {
      const r = sel.review || sel;
      if (r.id === reviewId) {
        r.detected_lang = nextLang;
        r.lang_overridden = true;
      }
    }
    state.candidateCardCache.delete(reviewId);

    if (state.allReviews.length > 0) {
      state.workspace.language_counts = recomputeLanguageCountsClient(
        state.allReviews,
        state.workspace.language_counts
      );
      state.workspace.ranked_reviews = filterAndRankReviewsClient(
        state.allReviews,
        state.workspace.active_tab.filters
      );
      renderFilterControls(state.workspace.active_tab, state.workspace.language_counts);
      if (isOnPoster) {
        renderSelectedReviewsList(state.workspace.selected_reviews, state.workspace.active_tab);
      }
      renderCandidateReviewsList(
        state.workspace.ranked_reviews,
        state.workspace.active_tab,
        state.workspace.profile
      );
    }

    try {
      await flushPendingFilterPersist();
      const res = await apiCall("PUT", "/api/reviews/language", {
        platform: state.platform,
        tab_id: tabId,
        review_id: reviewId,
        detected_lang: nextLang,
        persist_only: !isOnPoster && state.allReviews.length > 0,
      });
      if (!res.ok) {
        applyWorkspacePayload(res);
      }
    } catch (err) {
      showToast(t("toast.langTagFailed", { err }));
      loadWorkspace(state.platform, tabId);
    }
  }

  function toggleReviewExpanded(reviewId) {
    const isNowExpanded = !state.expandedReviewIds.has(reviewId);
    if (isNowExpanded) {
      state.expandedReviewIds.add(reviewId);
    } else {
      state.expandedReviewIds.delete(reviewId);
    }

    const cached = state.candidateCardCache.get(reviewId);
    if (cached) {
      cached.lastExpanded = isNowExpanded;
    }

    for (const li of document.querySelectorAll(`.review-item[data-review-id="${reviewId}"]`)) {
      li.classList.toggle("is-expanded", isNowExpanded);
      li.dataset.truncExpanded = isNowExpanded ? "1" : "0";
      const txt = li.querySelector(".rev-verbatim-text");
      if (txt) txt.classList.toggle("is-clamped", !isNowExpanded);
      for (const sn of li.querySelectorAll(".rev-sub-note")) {
        sn.classList.toggle("is-clamped-sub", !isNowExpanded);
      }
      const btn = li.querySelector(".rev-expand-btn");
      if (btn) {
        btn.textContent = t(isNowExpanded ? "review.showLess" : "review.readMore");
        btn.setAttribute("aria-expanded", isNowExpanded ? "true" : "false");
      }
    }
  }

  function runTruncationSyncPass(listEl, paneWidthKey) {
    if (!listEl) return;
    const pendingWrites = [];

    // PHASE 1: Pure DOM layout READS (single layout pass — zero layout thrashing!)
    for (const li of listEl.querySelectorAll(".review-item[data-review-id]")) {
      const revId = Number(li.dataset.reviewId);
      const isExpanded = state.expandedReviewIds.has(revId);
      const expKey = isExpanded ? "1" : "0";
      if (
        paneWidthKey !== "0" &&
        li.dataset.truncMeasuredW === paneWidthKey &&
        li.dataset.truncExpanded === expKey
      ) {
        continue;
      }

      const bodyWrap = li.querySelector(".rev-body-wrap");
      const textP = li.querySelector(".rev-verbatim-text");
      if (!bodyWrap || !textP) continue;

      let isLong = isExpanded;
      let measuredVisible = false;
      if (!isLong) {
        const ch = textP.clientHeight;
        if (ch > 0) {
          measuredVisible = true;
          isLong = textP.scrollHeight > ch + 2;
          if (!isLong) {
            for (const sn of li.querySelectorAll(".rev-sub-note")) {
              if (sn.scrollHeight > sn.clientHeight + 2) {
                isLong = true;
                break;
              }
            }
          }
        } else {
          // Fallback when list is inside a collapsed section or below content-visibility fold
          const r = state.reviewById.get(revId);
          isLong = Boolean(
            r &&
              ((r.original_text || "").length > 155 ||
                (r.translated_text || "").length > 88 ||
                (r.owner_reply_text || "").length > 88)
          );
        }
      } else {
        measuredVisible = true;
      }

      pendingWrites.push({
        li,
        bodyWrap,
        isExpanded,
        expKey,
        isLong,
        measuredVisible,
      });
    }

    // PHASE 2: Pure DOM WRITES (zero layout reads!)
    const readMoreLabel = t("review.readMore");
    const showLessLabel = t("review.showLess");
    for (let i = 0; i < pendingWrites.length; i++) {
      const w = pendingWrites[i];
      if (w.measuredVisible && paneWidthKey !== "0") {
        w.li.dataset.truncMeasuredW = paneWidthKey;
        w.li.dataset.truncExpanded = w.expKey;
      }
      w.bodyWrap.classList.toggle("is-expandable", w.isLong);
      let btn = w.bodyWrap.querySelector(".rev-expand-btn");
      if (w.isLong) {
        if (!btn) {
          btn = document.createElement("button");
          btn.type = "button";
          btn.className = "rev-expand-btn";
          btn.dataset.action = "toggle-expand";
          w.bodyWrap.appendChild(btn);
        }
        btn.textContent = w.isExpanded ? showLessLabel : readMoreLabel;
        btn.setAttribute("aria-expanded", w.isExpanded ? "true" : "false");
      } else if (btn) {
        btn.remove();
      }
    }
  }

  function scheduleTruncationSync(syncSelected = true, syncCandidate = true) {
    if (syncSelected) state.truncationDirtySelected = true;
    if (syncCandidate) state.truncationDirtyCandidate = true;
    if (state.truncationRafId) return;

    state.truncationRafId = requestAnimationFrame(() => {
      state.truncationRafId = 0;
      const doSel = state.truncationDirtySelected;
      const doCand = state.truncationDirtyCandidate;
      state.truncationDirtySelected = false;
      state.truncationDirtyCandidate = false;

      const leftPane = document.querySelector(".left-pane");
      const paneW = leftPane ? Math.round(leftPane.clientWidth) : 0;
      state.leftPaneWidth = paneW;
      const widthKey = String(paneW);

      if (doSel) {
        runTruncationSyncPass(document.getElementById("selected-reviews-list"), widthKey);
      }
      if (doCand) {
        runTruncationSyncPass(document.getElementById("candidate-reviews-list"), widthKey);
      }
    });
  }

  function syncTruncationControls(listEl) {
    if (!listEl) return;
    if (listEl.id === "selected-reviews-list") {
      scheduleTruncationSync(true, false);
    } else if (listEl.id === "candidate-reviews-list") {
      scheduleTruncationSync(false, true);
    }
  }

  function buildSelectedReviewListItem(item, indexInSelected, totalSelected) {
    const rev = item.review || item;
    const isExpanded = state.expandedReviewIds.has(rev.id);

    const li = document.createElement("li");
    li.className = `review-item is-selected${isExpanded ? " is-expanded" : ""}`;
    li.dataset.reviewId = String(rev.id);
    li.dataset.section = "selected";
    li.dataset.selectedIndex = String(indexInSelected);
    if (rev.detected_lang && rev.detected_lang !== "und") {
      li.lang = rev.detected_lang;
    }

    const topRow = document.createElement("div");
    topRow.className = "rev-top-row";

    const authorCluster = document.createElement("div");
    authorCluster.className = "rev-author-cluster";

    const dragGrip = document.createElement("span");
    dragGrip.className = "drag-grip";
    dragGrip.dataset.dragGrip = "1";
    dragGrip.title = t("review.dragHandleTitle");
    dragGrip.setAttribute("aria-hidden", "true");
    dragGrip.textContent = "⠿";

    const numBadge = document.createElement("span");
    numBadge.className = "order-num-badge";
    numBadge.textContent = `#${indexInSelected + 1}`;

    const authorSpan = document.createElement("span");
    authorSpan.className = "rev-author-name";
    authorSpan.textContent = rev.author_name;

    authorCluster.append(dragGrip, numBadge, authorSpan);
    topRow.appendChild(authorCluster);

    const actionsWrap = document.createElement("div");
    actionsWrap.className = "reorder-btns";

    if (indexInSelected > 0) {
      const firstBtn = document.createElement("button");
      firstBtn.type = "button";
      firstBtn.className = "btn btn-xs btn-ghost move-first-btn";
      firstBtn.dataset.action = "move-first";
      firstBtn.textContent = "#1";
      firstBtn.title = t("review.makeFirstTitle");
      actionsWrap.appendChild(firstBtn);
    }

    const upBtn = document.createElement("button");
    upBtn.type = "button";
    upBtn.className = "btn btn-xs btn-outline";
    upBtn.dataset.action = "move-up";
    upBtn.textContent = "↑";
    upBtn.disabled = indexInSelected === 0;
    upBtn.setAttribute("aria-label", t("review.moveEarlierAria", { author: rev.author_name }));

    const downBtn = document.createElement("button");
    downBtn.type = "button";
    downBtn.className = "btn btn-xs btn-outline";
    downBtn.dataset.action = "move-down";
    downBtn.textContent = "↓";
    downBtn.disabled = indexInSelected === totalSelected - 1;
    downBtn.setAttribute("aria-label", t("review.moveLaterAria", { author: rev.author_name }));

    const removeBtn = document.createElement("button");
    removeBtn.type = "button";
    removeBtn.className = "btn btn-xs btn-ghost remove-rev-btn";
    removeBtn.dataset.action = "remove";
    removeBtn.textContent = "✕";
    removeBtn.title = t("review.removeBtnAria", { author: rev.author_name });
    removeBtn.setAttribute("aria-label", t("review.removeBtnAria", { author: rev.author_name }));

    actionsWrap.append(upBtn, downBtn, removeBtn);
    topRow.appendChild(actionsWrap);

    const metaRow = document.createElement("div");
    metaRow.className = "rev-meta-row";

    const ratingChip = document.createElement("span");
    ratingChip.className = "rating-chip";
    const iconChar = state.platform === "tripadvisor" ? "●" : "★";
    ratingChip.textContent = `${rev.rating.toFixed(1)} ${iconChar}`;
    metaRow.appendChild(ratingChip);

    const activePreset = state.workspace?.active_tab?.filters?.ranking_preset || "most_recent";
    if (isAiRankingPreset(activePreset) && typeof item.composite_score === "number") {
      const jevChip = document.createElement("span");
      jevChip.className = "jev-score-chip";
      jevChip.textContent = `Jev ${item.composite_score.toFixed(0)}%`;
      if (item.jev) {
        jevChip.title = t("review.jevBadgeTitle", {
          clarity: (item.jev.clarity_score * 100).toFixed(0),
          specificity: (item.jev.specificity_score * 100).toFixed(0),
          warmth: (item.jev.warmth_score * 100).toFixed(0),
        });
      }
      metaRow.appendChild(jevChip);
    }

    const dateSpan = document.createElement("span");
    dateSpan.textContent = formatDate(rev.published_at, rev.raw_time_label);
    metaRow.appendChild(dateSpan);

    const langCluster = document.createElement("span");
    langCluster.className = "lang-tag-cluster";
    langCluster.appendChild(createLanguageFlagEl(rev.detected_lang));
    langCluster.appendChild(createLangTagSelectEl(rev.detected_lang, rev.author_name));
    metaRow.appendChild(langCluster);

    const bodyWrap = document.createElement("div");
    bodyWrap.className = "rev-body-wrap";

    const textP = document.createElement("p");
    textP.className = `rev-verbatim-text${isExpanded ? "" : " is-clamped"}`;
    textP.textContent = rev.original_text || t("review.emptyText");
    bodyWrap.appendChild(textP);

    if (rev.translated_text) {
      const trNote = document.createElement("p");
      trNote.className = `rev-sub-note${isExpanded ? "" : " is-clamped-sub"}`;
      trNote.textContent = t("review.googleTransNote", { text: rev.translated_text });
      bodyWrap.appendChild(trNote);
    }
    if (rev.owner_reply_text) {
      const repNote = document.createElement("p");
      repNote.className = `rev-sub-note${isExpanded ? "" : " is-clamped-sub"}`;
      repNote.textContent = t("review.ownerReplyNote", { text: rev.owner_reply_text });
      bodyWrap.appendChild(repNote);
    }

    li.append(topRow, metaRow, bodyWrap);
    return li;
  }

  function getOrUpdateCandidateCardEl(item, selectedOrderMap, showAiBadges) {
    const rev = item.review || item;
    const orderIdx = selectedOrderMap.has(rev.id) ? selectedOrderMap.get(rev.id) : -1;
    const isPicked = orderIdx >= 0;
    const isExpanded = state.expandedReviewIds.has(rev.id);

    let cached = state.candidateCardCache.get(rev.id);
    if (!cached) {
      const li = document.createElement("li");
      li.className = "review-item";
      li.dataset.reviewId = String(rev.id);
      li.dataset.section = "candidate";
      if (rev.detected_lang && rev.detected_lang !== "und") {
        li.lang = rev.detected_lang;
      }

      const topRow = document.createElement("div");
      topRow.className = "rev-top-row";

      const authorCluster = document.createElement("div");
      authorCluster.className = "rev-author-cluster";

      const dragGrip = document.createElement("span");
      dragGrip.className = "drag-grip";
      dragGrip.dataset.dragGrip = "1";
      dragGrip.title = t("review.dragHandleTitle");
      dragGrip.setAttribute("aria-hidden", "true");
      dragGrip.textContent = "⠿";

      const authorSpan = document.createElement("span");
      authorSpan.className = "rev-author-name";
      authorSpan.textContent = rev.author_name;

      authorCluster.append(dragGrip, authorSpan);
      topRow.appendChild(authorCluster);

      const actionsWrap = document.createElement("div");
      actionsWrap.className = "reorder-btns";

      const pickBtn = document.createElement("button");
      pickBtn.type = "button";
      pickBtn.className = "select-order-pill";
      pickBtn.dataset.action = "toggle-pick";
      actionsWrap.appendChild(pickBtn);
      topRow.appendChild(actionsWrap);

      const metaRow = document.createElement("div");
      metaRow.className = "rev-meta-row";

      const ratingChip = document.createElement("span");
      ratingChip.className = "rating-chip";
      const iconChar = state.platform === "tripadvisor" ? "●" : "★";
      ratingChip.textContent = `${rev.rating.toFixed(1)} ${iconChar}`;

      const rankChip = document.createElement("span");
      rankChip.className = "lang-rank-chip";
      rankChip.hidden = true;

      const jevChip = document.createElement("span");
      jevChip.className = "jev-score-chip";
      jevChip.hidden = true;

      const dateSpan = document.createElement("span");
      dateSpan.textContent = formatDate(rev.published_at, rev.raw_time_label);

      const langCluster = document.createElement("span");
      langCluster.className = "lang-tag-cluster";
      langCluster.appendChild(createLanguageFlagEl(rev.detected_lang));
      langCluster.appendChild(createLangTagSelectEl(rev.detected_lang, rev.author_name));

      metaRow.append(ratingChip, rankChip, jevChip, dateSpan, langCluster);

      const bodyWrap = document.createElement("div");
      bodyWrap.className = "rev-body-wrap";

      const textP = document.createElement("p");
      textP.className = "rev-verbatim-text is-clamped";
      textP.textContent = rev.original_text || t("review.emptyText");
      bodyWrap.appendChild(textP);

      const subNotes = [];
      if (rev.translated_text) {
        const trNote = document.createElement("p");
        trNote.className = "rev-sub-note is-clamped-sub";
        trNote.textContent = t("review.googleTransNote", { text: rev.translated_text });
        bodyWrap.appendChild(trNote);
        subNotes.push(trNote);
      }
      if (rev.owner_reply_text) {
        const repNote = document.createElement("p");
        repNote.className = "rev-sub-note is-clamped-sub";
        repNote.textContent = t("review.ownerReplyNote", { text: rev.owner_reply_text });
        bodyWrap.appendChild(repNote);
        subNotes.push(repNote);
      }

      li.append(topRow, metaRow, bodyWrap);

      cached = {
        li,
        pickBtn,
        rankChip,
        jevChip,
        textP,
        subNotes,
        authorName: rev.author_name,
        detectedLang: rev.detected_lang,
        lastOrderIdx: -2,
        lastExpanded: false,
        lastRankKey: "",
        lastScoreKey: "",
      };
      state.candidateCardCache.set(rev.id, cached);
    }

    if (cached.lastOrderIdx !== orderIdx) {
      cached.lastOrderIdx = orderIdx;
      cached.li.classList.toggle("is-selected", isPicked);
      cached.pickBtn.classList.toggle("is-picked", isPicked);
      cached.pickBtn.setAttribute("aria-pressed", isPicked ? "true" : "false");
      if (isPicked) {
        cached.pickBtn.textContent = t("review.onPageBadge", { num: orderIdx + 1 });
        const rmLabel = t("review.removeBtnAria", { author: cached.authorName });
        cached.pickBtn.title = rmLabel;
        cached.pickBtn.setAttribute("aria-label", rmLabel);
      } else {
        cached.pickBtn.textContent = t("review.addBtn");
        cached.pickBtn.removeAttribute("title");
        cached.pickBtn.setAttribute(
          "aria-label",
          t("review.addBtnAria", { author: cached.authorName })
        );
      }
    }

    if (cached.lastExpanded !== isExpanded) {
      cached.lastExpanded = isExpanded;
      cached.li.classList.toggle("is-expanded", isExpanded);
      cached.textP.classList.toggle("is-clamped", !isExpanded);
      for (const sn of cached.subNotes) {
        sn.classList.toggle("is-clamped-sub", !isExpanded);
      }
    }

    const wantRank = showAiBadges && typeof item.lang_rank === "number";
    const rankKey = wantRank ? `${item.lang_rank}|${cached.detectedLang}` : "";
    if (cached.lastRankKey !== rankKey) {
      cached.lastRankKey = rankKey;
      if (wantRank) {
        cached.rankChip.textContent = t("review.rankInLang", {
          rank: item.lang_rank,
          lang:
            !cached.detectedLang || cached.detectedLang === "und"
              ? t("review.langUnd")
              : cached.detectedLang.toUpperCase(),
        });
        cached.rankChip.hidden = false;
      } else {
        cached.rankChip.hidden = true;
      }
    }

    const wantScore = showAiBadges && typeof item.composite_score === "number";
    const scoreKey = wantScore ? item.composite_score.toFixed(0) : "";
    if (cached.lastScoreKey !== scoreKey) {
      cached.lastScoreKey = scoreKey;
      if (wantScore) {
        cached.jevChip.textContent = `Jev ${scoreKey}%`;
        if (item.jev) {
          cached.jevChip.title = t("review.jevBadgeTitle", {
            clarity: (item.jev.clarity_score * 100).toFixed(0),
            specificity: (item.jev.specificity_score * 100).toFixed(0),
            warmth: (item.jev.warmth_score * 100).toFixed(0),
          });
        }
        cached.jevChip.hidden = false;
      } else {
        cached.jevChip.hidden = true;
      }
    }

    return cached.li;
  }

  const candidateSentinelLi = document.createElement("li");
  candidateSentinelLi.className = "candidate-load-more-item";
  const candidateLoadMoreBtn = document.createElement("button");
  candidateLoadMoreBtn.type = "button";
  candidateLoadMoreBtn.className = "btn btn-outline btn-xs full-width";
  candidateLoadMoreBtn.dataset.action = "load-more-candidates";
  candidateSentinelLi.appendChild(candidateLoadMoreBtn);
  let candidateScrollObserver = null;

  function appendNextCandidateBatch(batchSize = CANDIDATE_BATCH_SIZE) {
    const candUl = document.getElementById("candidate-reviews-list");
    if (!candUl) return;
    const entries = state.candidateEntries;
    if (state.candidateRenderCursor >= entries.length) {
      if (candidateSentinelLi.parentElement) candidateSentinelLi.remove();
      return;
    }

    const frag = document.createDocumentFragment();
    let reviewsAdded = 0;
    let idx = state.candidateRenderCursor;

    while (idx < entries.length && reviewsAdded < batchSize) {
      const entry = entries[idx++];
      if (entry.kind === "header") {
        const hdrLi = document.createElement("li");
        hdrLi.className = "lang-group-header";

        const titleWrap = document.createElement("span");
        titleWrap.className = "lang-group-title";
        if (entry.code !== "und") {
          titleWrap.appendChild(createLanguageFlagEl(entry.code));
        }
        const titleSpan = document.createElement("span");
        titleSpan.textContent = t("candidates.groupBestWritten", {
          lang: entry.langLabel,
          count: entry.count,
        });
        titleWrap.appendChild(titleSpan);

        const pickBtn = document.createElement("button");
        pickBtn.type = "button";
        pickBtn.className = "btn btn-xs btn-outline";
        pickBtn.dataset.action = "pick-group";
        pickBtn.dataset.topIds = entry.topIds.join(",");
        pickBtn.textContent = t("candidates.pickTopN", { count: entry.topIds.length });

        hdrLi.append(titleWrap, pickBtn);
        frag.appendChild(hdrLi);
      } else {
        frag.appendChild(
          getOrUpdateCandidateCardEl(
            entry.item,
            state.currentSelectedOrderMap,
            state.currentShowAiBadges
          )
        );
        reviewsAdded += 1;
      }
    }

    state.candidateRenderCursor = idx;

    if (candidateSentinelLi.parentElement === candUl) {
      candUl.insertBefore(frag, candidateSentinelLi);
    } else {
      candUl.appendChild(frag);
    }

    if (state.candidateRenderCursor < entries.length) {
      let remainingReviews = 0;
      for (let i = state.candidateRenderCursor; i < entries.length; i++) {
        if (entries[i].kind === "review") remainingReviews += 1;
      }
      if (remainingReviews > 0) {
        candidateLoadMoreBtn.textContent = `+ ${remainingReviews}`;
        if (candidateSentinelLi.parentElement !== candUl) {
          candUl.appendChild(candidateSentinelLi);
        }
      } else if (candidateSentinelLi.parentElement) {
        candidateSentinelLi.remove();
      }
    } else if (candidateSentinelLi.parentElement) {
      candidateSentinelLi.remove();
    }

    scheduleTruncationSync(false, true);
  }

  function renderSelectedReviewsList(selectedReviews, activeTab) {
    document.getElementById("selected-count-badge").textContent = String(selectedReviews.length);
    const selUl = document.getElementById("selected-reviews-list");
    const frag = document.createDocumentFragment();

    if (selectedReviews.length === 0) {
      const emptyLi = document.createElement("li");
      emptyLi.className = "helper-caption selected-empty-drop-hint";
      emptyLi.textContent = t("selected.empty");
      frag.appendChild(emptyLi);
    } else {
      selectedReviews.forEach((item, idx) => {
        frag.appendChild(buildSelectedReviewListItem(item, idx, selectedReviews.length));
      });
    }
    selUl.replaceChildren(frag);
    scheduleTruncationSync(true, false);
  }

  function renderCandidateReviewsList(rankedReviews, activeTab, profile) {
    document.getElementById("candidate-count-badge").textContent = String(rankedReviews.length);
    if (profile) {
      document.getElementById("source-caption").textContent = formatSourceLabel(
        profile.source_label
      );
    }

    const selectedOrderMap = new Map();
    activeTab.selected_review_ids.forEach((id, idx) => {
      selectedOrderMap.set(id, idx);
    });

    const activePreset = activeTab.filters.ranking_preset || "most_recent";
    const showAiBadges = isAiRankingPreset(activePreset);
    const isMixedLangs = !activeTab.filters.languages || activeTab.filters.languages.length !== 1;
    const shouldGroupByLang = showAiBadges && isMixedLangs;

    const entries = [];
    if (shouldGroupByLang) {
      const langNames = new Map(
        (state.workspace.language_counts || []).map((lc) => [
          lc.code,
          formatLangName(lc.code, lc.name),
        ])
      );
      const groups = new Map();
      for (const item of rankedReviews) {
        const code = item.detected_lang || "und";
        if (!groups.has(code)) groups.set(code, []);
        groups.get(code).push(item);
      }
      const sortedGroups = [...groups.entries()].sort((a, b) => b[1].length - a[1].length);

      for (const [code, groupItems] of sortedGroups) {
        entries.push({
          kind: "header",
          code,
          langLabel: langNames.get(code) || code.toUpperCase(),
          count: groupItems.length,
          topIds: groupItems.slice(0, 3).map((it) => (it.review ? it.review.id : it.id)),
        });
        for (const item of groupItems) {
          entries.push({ kind: "review", item });
        }
      }
    } else {
      for (const item of rankedReviews) {
        entries.push({ kind: "review", item });
      }
    }

    state.candidateEntries = entries;
    state.candidateRenderCursor = 0;
    state.currentSelectedOrderMap = selectedOrderMap;
    state.currentShowAiBadges = showAiBadges;

    const candUl = document.getElementById("candidate-reviews-list");
    candUl.replaceChildren();
    appendNextCandidateBatch(CANDIDATE_BATCH_SIZE);
  }

  function renderReviewLists(selectedReviews, rankedReviews, activeTab, profile) {
    renderSelectedReviewsList(selectedReviews, activeTab);
    renderCandidateReviewsList(rankedReviews, activeTab, profile);
  }

  function buildEditHotspotEl(hotspot, scale) {
    const isLeaveQr = hotspot.kind === "qr_url";
    const isReadQr = hotspot.kind === "read_qr_url";
    const label = isLeaveQr
      ? t("editQr.hoverTitle")
      : isReadQr
        ? t("editReadQr.hoverTitle")
        : t("editTitle.hoverTitle");

    const hit = document.createElement("div");
    hit.className = "sheet-edit-hitbox";
    hit.dataset.editKind = hotspot.kind;
    hit.title = label;
    hit.style.left = `${(hotspot.x_pt * scale).toFixed(1)}px`;
    hit.style.top = `${(hotspot.y_pt * scale).toFixed(1)}px`;
    hit.style.width = `${(hotspot.width_pt * scale).toFixed(1)}px`;
    hit.style.height = `${(hotspot.height_pt * scale).toFixed(1)}px`;

    const openEditor = (e) => {
      e.stopPropagation();
      if (isLeaveQr) {
        openEditQrModal("leave");
      } else if (isReadQr) {
        openEditQrModal("read");
      } else {
        openEditStoreInfoModal();
      }
    };

    hit.addEventListener("click", openEditor);

    const btn = document.createElement("button");
    btn.type = "button";
    btn.className = "sheet-edit-btn";
    btn.title = label;
    btn.setAttribute("aria-label", label);
    btn.innerHTML =
      '<svg viewBox="0 0 16 16" width="12" height="12" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M11.5 2.5a1.4 1.4 0 0 1 2 2L5.2 12.8 2 13.8l1-3.2 8.5-8.1Z"/></svg>';
    btn.addEventListener("click", openEditor);

    hit.appendChild(btn);
    return hit;
  }

  function renderPosterInteractiveOverlay() {
    const overlay = document.getElementById("poster-interactive-overlay");
    if (!overlay) return;
    overlay.replaceChildren();

    if (!state.workspace || !state.workspace.render) {
      overlay.hidden = true;
      return;
    }

    overlay.hidden = false;
    const render = state.workspace.render;
    const scale = state.sheetScale || 1;

    if (state.previewMode === "main_poster") {
      const slots = render.card_slots || [];
      for (const slot of slots) {
        const rev = state.reviewById.get(slot.review_id);
        const author = rev ? rev.author_name : `#${slot.index + 1}`;

        const hit = document.createElement("div");
        hit.className = "sheet-card-hitbox";
        hit.dataset.reviewId = String(slot.review_id);
        hit.dataset.slotIndex = String(slot.index);
        hit.title = t("review.sheetDragTitle");
        hit.style.left = `${(slot.x_pt * scale).toFixed(1)}px`;
        hit.style.top = `${(slot.y_pt * scale).toFixed(1)}px`;
        hit.style.width = `${(slot.width_pt * scale).toFixed(1)}px`;
        hit.style.height = `${(slot.height_pt * scale).toFixed(1)}px`;

        const bar = document.createElement("div");
        bar.className = "sheet-card-hover-bar";

        const chip = document.createElement("span");
        chip.className = "sheet-slot-chip";
        chip.textContent = `#${slot.index + 1}`;

        const rmBtn = document.createElement("button");
        rmBtn.type = "button";
        rmBtn.className = "sheet-remove-btn";
        rmBtn.textContent = "✕";
        rmBtn.title = t("review.removeBtnAria", { author });
        rmBtn.setAttribute("aria-label", t("review.removeBtnAria", { author }));
        rmBtn.addEventListener("click", (e) => {
          e.stopPropagation();
          toggleReviewSelection(slot.review_id, false);
        });

        bar.append(chip, rmBtn);
        hit.appendChild(bar);
        overlay.appendChild(hit);
      }

      const hotspots = render.main_edit_hotspots || [];
      for (const hotspot of hotspots) {
        overlay.appendChild(buildEditHotspotEl(hotspot, scale));
      }
    } else if (state.previewMode === "qr_card") {
      const hotspots = render.qr_card_edit_hotspots || [];
      for (const hotspot of hotspots) {
        overlay.appendChild(buildEditHotspotEl(hotspot, scale));
      }
    }
  }

  function fitPreviewSvgToStage() {
    const frame = document.getElementById("svg-sheet-frame");
    const box = document.getElementById("sheet-canvas-box");
    const mount = document.getElementById("sheet-svg-mount");
    if (!frame || !box || !mount) return;
    const svgEl = mount.querySelector("svg");
    if (!svgEl) return;

    const vb = (svgEl.getAttribute("viewBox") || "").trim().split(/\s+/).map(Number);
    const vbW = vb.length === 4 && vb[2] > 0 ? vb[2] : 595.28;
    const vbH = vb.length === 4 && vb[3] > 0 ? vb[3] : 841.89;

    const rect = frame.getBoundingClientRect();
    const availW = Math.max(rect.width - 4, 120);
    const availH = Math.max(rect.height - 4, 120);
    const scale = Math.min(availW / vbW, availH / vbH);

    const wPx = Math.floor(vbW * scale);
    const hPx = Math.floor(vbH * scale);
    box.style.width = `${wPx}px`;
    box.style.height = `${hPx}px`;
    svgEl.style.width = "100%";
    svgEl.style.height = "100%";
    state.sheetScale = wPx / vbW;
    renderPosterInteractiveOverlay();
  }

  function syncPreviewModeButtons() {
    const isQr = state.previewMode === "qr_card";
    const pairs = [
      ["btn-view-poster", "btn-view-qrcard"],
      ["btn-expand-mode-poster", "btn-expand-mode-qrcard"],
    ];
    for (const [posterId, qrId] of pairs) {
      const posterBtn = document.getElementById(posterId);
      const qrBtn = document.getElementById(qrId);
      if (posterBtn) {
        posterBtn.classList.toggle("active", !isQr);
        posterBtn.setAttribute("aria-pressed", !isQr ? "true" : "false");
      }
      if (qrBtn) {
        qrBtn.classList.toggle("active", isQr);
        qrBtn.setAttribute("aria-pressed", isQr ? "true" : "false");
      }
    }
  }

  function updateExpandZoomLabel() {
    const fitBtn = document.getElementById("btn-expand-zoom-fit");
    if (!fitBtn) return;
    if (state.expandZoom === "fit") {
      fitBtn.textContent = t("preview.zoomFit");
    } else {
      fitBtn.textContent = `${Math.round(state.expandZoom * 100)}%`;
    }
  }

  function fitExpandedPreviewSvg() {
    const stage = document.getElementById("expand-preview-stage");
    const canvas = document.getElementById("expand-preview-canvas");
    if (!stage || !canvas) return;
    const svgEl = canvas.querySelector("svg");
    if (!svgEl) return;

    const vb = (svgEl.getAttribute("viewBox") || "").trim().split(/\s+/).map(Number);
    const vbW = vb.length === 4 && vb[2] > 0 ? vb[2] : 595.28;
    const vbH = vb.length === 4 && vb[3] > 0 ? vb[3] : 841.89;

    const rect = stage.getBoundingClientRect();
    const availW = Math.max(rect.width - 36, 160);
    const availH = Math.max(rect.height - 36, 160);
    const baseFitScale = Math.min(availW / vbW, availH / vbH);
    const zoomMult = state.expandZoom === "fit" ? 1 : state.expandZoom;

    const wPx = Math.floor(vbW * baseFitScale * zoomMult);
    const hPx = Math.floor(vbH * baseFitScale * zoomMult);
    canvas.style.width = `${wPx}px`;
    canvas.style.height = `${hPx}px`;
    svgEl.style.width = "100%";
    svgEl.style.height = "100%";
    updateExpandZoomLabel();
  }

  function renderExpandedPreview() {
    if (!state.workspace || !state.workspace.render) return;
    const canvas = document.getElementById("expand-preview-canvas");
    if (!canvas) return;
    const render = state.workspace.render;
    const markup =
      state.previewMode === "qr_card" ? render.standalone_qr_svg : render.main_poster_svg;
    canvas.innerHTML = markup;
    syncPreviewModeButtons();
    fitExpandedPreviewSvg();
  }

  function openExpandedPreview() {
    if (!state.workspace || !state.workspace.render) return;
    state.expandZoom = "fit";
    const dlg = document.getElementById("dialog-preview-expand");
    if (!dlg) return;
    dlg.showModal();
    requestAnimationFrame(() => {
      renderExpandedPreview();
    });
  }

  function renderPreviewSvg(render) {
    const mount = document.getElementById("sheet-svg-mount");
    if (!mount) return;
    const markup =
      state.previewMode === "qr_card" ? render.standalone_qr_svg : render.main_poster_svg;
    const previewKey = `${state.previewMode}|${markup}`;
    if (state.lastMountedPreviewKey !== previewKey) {
      state.lastMountedPreviewKey = previewKey;
      mount.innerHTML = markup;
      fitPreviewSvgToStage();
    } else {
      renderPosterInteractiveOverlay();
    }
    const expandDlg = document.getElementById("dialog-preview-expand");
    if (expandDlg && expandDlg.open) {
      renderExpandedPreview();
    }
  }

  if (typeof ResizeObserver === "function") {
    window.addEventListener("DOMContentLoaded", () => {
      const stage = document.getElementById("preview-stage-wrapper");
      if (stage) {
        new ResizeObserver(() => fitPreviewSvgToStage()).observe(stage);
      }
      const expandStage = document.getElementById("expand-preview-stage");
      if (expandStage) {
        new ResizeObserver(() => {
          const dlg = document.getElementById("dialog-preview-expand");
          if (dlg && dlg.open) {
            fitExpandedPreviewSvg();
          }
        }).observe(expandStage);
      }
      const leftPane = document.querySelector(".left-pane");
      if (leftPane) {
        new ResizeObserver((entries) => {
          const entry = entries && entries[0];
          const nextW = entry ? Math.round(entry.contentRect.width) : Math.round(leftPane.clientWidth);
          if (nextW > 0 && nextW !== state.leftPaneWidth) {
            state.leftPaneWidth = nextW;
            scheduleTruncationSync(true, true);
          }
        }).observe(leftPane);
      }
    });
  }

  async function updateActiveTab(partial) {
    if (!state.workspace || !state.workspace.active_tab) return;
    const cur = state.workspace.active_tab;
    // Cancel any debounced filter-only persist since this PUT saves the latest filters too
    if (state.filterPersistTimer) {
      clearTimeout(state.filterPersistTimer);
      state.filterPersistTimer = null;
    }
    state.pendingPersistPayload = null;
    const reqSeq = ++state.tabMutationSeq;
    try {
      const ws = await apiCall("PUT", "/api/tabs", {
        id: cur.id,
        name: partial.name !== undefined ? partial.name : cur.name,
        filters: partial.filters !== undefined ? partial.filters : cur.filters,
        selected_review_ids:
          partial.selected_review_ids !== undefined
            ? partial.selected_review_ids
            : cur.selected_review_ids,
        layout: partial.layout !== undefined ? partial.layout : cur.layout,
        skip_all_reviews: state.allReviews.length > 0,
      });
      if (reqSeq !== state.tabMutationSeq) return;
      applyWorkspacePayload(ws);
    } catch (err) {
      showToast(t("toast.updateFailed", { err }));
    }
  }

  function toggleReviewSelection(reviewId, shouldSelect) {
    if (!state.workspace) return;
    const ids = [...state.workspace.active_tab.selected_review_ids];
    const next = shouldSelect
      ? ids.includes(reviewId)
        ? ids
        : [...ids, reviewId]
      : ids.filter((id) => id !== reviewId);
    updateActiveTab({ selected_review_ids: next });
  }

  function moveSelectedReview(idx, delta) {
    moveSelectedReviewToIndex(idx, idx + delta);
  }

  function moveSelectedReviewToIndex(idx, target) {
    if (!state.workspace) return;
    const ids = [...state.workspace.active_tab.selected_review_ids];
    if (idx < 0 || idx >= ids.length || target < 0 || target >= ids.length || idx === target) {
      return;
    }
    const [moved] = ids.splice(idx, 1);
    ids.splice(target, 0, moved);
    updateActiveTab({ selected_review_ids: ids });
  }

  // =========================================================================
  // Resource-Efficient, Consistent-Size Pointer Drag-and-Drop Engine
  // Supports:
  //   1. Reordering placed cards directly on the output sheet
  //   2. Dragging reviews from the left column (Section 2 or 3) onto the sheet
  //   3. Dragging reviews into / within Section 2 ("Highlighted on This Page")
  // =========================================================================
  function estimateWrappedLineCount(text, maxWidthPt, fontPt) {
    const safeMax = Math.max(maxWidthPt, 36);
    const avgCharW = fontPt * 0.515;
    const spaceW = fontPt * 0.27;
    let lines = 0;

    for (const para of String(text || "").split("\n")) {
      const trimmed = para.trim();
      if (!trimmed) {
        if (lines > 0) lines += 1;
        continue;
      }
      let curW = 0;
      for (const word of trimmed.split(/\s+/)) {
        const wLen = word.length * avgCharW;
        const cand = curW === 0 ? wLen : curW + spaceW + wLen;
        if (cand <= safeMax) {
          curW = cand;
        } else {
          if (curW > 0) lines += 1;
          if (wLen > safeMax) {
            const extra = Math.floor(wLen / safeMax);
            lines += extra;
            curW = wLen - extra * safeMax;
          } else {
            curW = wLen;
          }
        }
      }
      if (curW > 0) lines += 1;
    }
    return Math.max(lines, 1);
  }

  function estimateReviewCardHeightPt(review, cardWidthPt, fontPt, layout) {
    const padX = Math.min(20, Math.max(10, fontPt * 1.15));
    const padY = Math.min(18, Math.max(9, fontPt * 1.05));
    const innerW = Math.max(60, cardWidthPt - 2 * padX);

    const hasTrans = Boolean(
      layout.use_google_translation && review.translated_text && review.translated_text.trim()
    );
    const activeText = hasTrans ? review.translated_text : review.original_text || "";
    const bodyLines = estimateWrappedLineCount(activeText, innerW, fontPt);

    let totalH =
      padY * 2 + fontPt * (1.25 + 1.3 + 0.55) + bodyLines * (fontPt * 1.38);
    if (hasTrans) {
      totalH += fontPt * 1.35;
    }
    if (
      layout.show_owner_replies &&
      review.owner_reply_text &&
      review.owner_reply_text.trim()
    ) {
      const repFont = Math.max(7.5, fontPt * 0.88);
      const repLines = estimateWrappedLineCount(
        review.owner_reply_text,
        innerW - 14,
        repFont
      );
      totalH += fontPt * 0.65 + repFont * 1.45 + repLines * (repFont * 1.32) + 10;
    }
    return totalH;
  }

  function initDragAndDrop() {
    let drag = null;
    let rafId = 0;
    let suppressNextClick = false;

    // Singleton reusable empty frames (allocated once, toggled on demand — zero GC churn)
    const ghostFrameEl = document.createElement("div");
    ghostFrameEl.className = "drag-ghost-frame";
    ghostFrameEl.hidden = true;
    const ghostRemoveBadgeEl = document.createElement("span");
    ghostRemoveBadgeEl.className = "drag-remove-badge";
    ghostRemoveBadgeEl.hidden = true;
    ghostFrameEl.appendChild(ghostRemoveBadgeEl);
    document.body.appendChild(ghostFrameEl);

    const sheetHighlightEl = document.createElement("div");
    sheetHighlightEl.className = "drop-slot-highlight";
    sheetHighlightEl.hidden = true;
    const sheetHighlightBadgeEl = document.createElement("span");
    sheetHighlightBadgeEl.className = "drop-slot-badge";
    sheetHighlightEl.appendChild(sheetHighlightBadgeEl);

    const leftSlotFrameEl = document.createElement("li");
    leftSlotFrameEl.className = "left-drop-slot-frame";
    leftSlotFrameEl.setAttribute("aria-hidden", "true");

    document.addEventListener(
      "click",
      (e) => {
        if (suppressNextClick) {
          suppressNextClick = false;
          e.preventDefault();
          e.stopPropagation();
        }
      },
      true
    );

    // Prevent accidental browser text selection or native drag on reviews
    document.addEventListener("selectstart", (e) => {
      const el = e.target && e.target.nodeType === 1 ? e.target : e.target && e.target.parentElement;
      if (el && el.closest(".review-item, #svg-sheet-frame")) {
        e.preventDefault();
      }
    });

    document.addEventListener("dragstart", (e) => {
      const el = e.target && e.target.nodeType === 1 ? e.target : e.target && e.target.parentElement;
      if (el && el.closest(".review-item, #svg-sheet-frame")) {
        e.preventDefault();
      }
    });

    function prepareActiveDragSession(d) {
      if (state.previewMode === "qr_card" && state.workspace) {
        state.previewMode = "main_poster";
        syncPreviewModeButtons();
        renderPreviewSvg(state.workspace.render);
      }

      const ws = state.workspace;
      const render = ws.render;
      const fit = render.fit_report;
      const region = render.cards_region;
      const slots = render.card_slots || [];
      const layout = ws.active_tab.layout;
      const selectedIds = [...ws.active_tab.selected_review_ids];
      const existingIndex = selectedIds.indexOf(d.reviewId);
      const review = state.reviewById.get(d.reviewId);

      const sheetBox = document.getElementById("sheet-canvas-box");
      const overlay = document.getElementById("poster-interactive-overlay");
      const sheetRect = sheetBox.getBoundingClientRect();
      const pxPerPt = sheetRect.width / (fit.page_width_pt || 595.28);

      const baseFontPt =
        fit.selected_count > 0
          ? fit.effective_font_pt
          : layout.font_mode === "manual"
            ? layout.manual_font_pt
            : 14.0;
      const gapPt = region.gap_pt || Math.min(15, Math.max(7.5, baseFontPt * 0.92));
      const hasEmbedded = region.embedded_store_card_h_pt > 0;

      // Map existing slot heights for fast O(1) lookup
      const slotById = new Map();
      for (const s of slots) slotById.set(s.review_id, s);

      // Compute projected grid column count when dragging a new item vs reordering
      const projTotalCount = existingIndex >= 0 ? selectedIds.length : selectedIds.length + 1;
      const remAfterHero = region.spotlight_first
        ? Math.max(0, projTotalCount - 1)
        : projTotalCount;
      let projCols = Math.max(1, region.columns || 1);
      if (existingIndex === -1) {
        if (projTotalCount === 1) {
          projCols = hasEmbedded && region.width_pt >= 310 ? 2 : 1;
        } else if (projCols <= 1 && remAfterHero >= 2 && region.width_pt >= 310) {
          projCols = 2;
        }
      }
      const maxUsefulCols = hasEmbedded ? remAfterHero + 1 : Math.max(1, remAfterHero);
      projCols = Math.max(1, Math.min(projCols, maxUsefulCols));
      const projColWidthPt =
        projCols <= 1
          ? region.width_pt
          : (region.width_pt - (projCols - 1) * gapPt) / projCols;

      function cardHeightFor(revId, isSpotlight, colW) {
        const ex = slotById.get(revId);
        if (
          ex &&
          Boolean(ex.is_spotlight) === Boolean(isSpotlight) &&
          Math.abs(ex.width_pt - (isSpotlight ? region.width_pt : colW)) < 3
        ) {
          return ex.height_pt;
        }
        const r = state.reviewById.get(revId);
        if (!r) return 90;
        const w = isSpotlight ? region.width_pt : colW;
        const fPt = isSpotlight ? Math.min(baseFontPt * 1.14, 21.0) : baseFontPt;
        return estimateReviewCardHeightPt(r, w, fPt, layout);
      }

      // Consistent empty floating frame size (matches the card's exact footprint on the paper sheet)
      const existingSlot = slotById.get(d.reviewId);
      let ghostWidthPt;
      let ghostHeightPt;
      if (existingSlot && !existingSlot.is_spotlight) {
        ghostWidthPt = existingSlot.width_pt;
        ghostHeightPt = existingSlot.height_pt;
      } else if (region.spotlight_first && projTotalCount === 1) {
        ghostWidthPt = region.width_pt;
        ghostHeightPt = cardHeightFor(d.reviewId, true, region.width_pt);
      } else {
        ghostWidthPt = projColWidthPt;
        ghostHeightPt = cardHeightFor(d.reviewId, false, projColWidthPt);
      }

      const frameW = Math.max(48, Math.round(ghostWidthPt * pxPerPt));
      const frameH = Math.max(32, Math.round(ghostHeightPt * pxPerPt));

      // Anchor point so cursor holds the empty frame naturally without jumping off-screen
      let anchorX = frameW * 0.5;
      let anchorY = Math.min(28, frameH * 0.35);
      if (d.sourceKind === "sheet" && existingSlot) {
        const slotLeft = sheetRect.left + existingSlot.x_pt * pxPerPt;
        const slotTop = sheetRect.top + existingSlot.y_pt * pxPerPt;
        anchorX = Math.max(12, Math.min(frameW - 12, d.startX - slotLeft));
        anchorY = Math.max(10, Math.min(frameH - 10, d.startY - slotTop));
      }

      ghostFrameEl.classList.remove("is-removing");
      ghostRemoveBadgeEl.hidden = true;
      ghostFrameEl.style.width = `${frameW}px`;
      ghostFrameEl.style.height = `${frameH}px`;
      ghostFrameEl.style.transform = `translate3d(${Math.round(d.lastX - anchorX)}px, ${Math.round(d.lastY - anchorY)}px, 0)`;
      ghostFrameEl.hidden = false;

      if (overlay && sheetHighlightEl.parentElement !== overlay) {
        overlay.appendChild(sheetHighlightEl);
      }
      sheetHighlightEl.hidden = true;

      // Cache left selected-list geometry once so pointermove never forces reflow
      const selListEl = document.getElementById("selected-reviews-list");
      const selBodyEl = document.getElementById("selected-section-body");
      const selCardEl = document.getElementById("selected-list-card");
      const selVisible = Boolean(selBodyEl && !selBodyEl.hidden && selListEl);
      const selDropRect = selCardEl ? selCardEl.getBoundingClientRect() : null;
      const selItemNodes = selVisible
        ? [...selListEl.querySelectorAll(".review-item[data-review-id]")].filter(
            (el) => Number(el.dataset.reviewId) !== d.reviewId
          )
        : [];
      const selItemMidYs = selItemNodes.map((el) => {
        const r = el.getBoundingClientRect();
        return r.top + r.height * 0.5;
      });

      // Dim source elements subtly
      d.sourceEl.classList.add("is-drag-source");
      const svgCardGroup = document.querySelector(
        `#sheet-svg-mount .poster-review-card[data-review-id="${d.reviewId}"]`
      );
      if (svgCardGroup) svgCardGroup.classList.add("is-drag-source-svg");
      const sheetHitbox = document.querySelector(
        `#poster-interactive-overlay .sheet-card-hitbox[data-review-id="${d.reviewId}"]`
      );
      if (sheetHitbox) sheetHitbox.classList.add("is-drag-source");

      document.body.classList.add("is-dragging-review");

      d.review = review;
      d.selectedIds = selectedIds;
      d.existingIndex = existingIndex;
      d.sheetRect = sheetRect;
      d.pxPerPt = pxPerPt;
      d.pageHeightPt = fit.page_height_pt || 841.89;
      d.region = region;
      d.slots = slots;
      d.gapPt = gapPt;
      d.hasEmbedded = hasEmbedded;
      d.projCols = projCols;
      d.projColWidthPt = projColWidthPt;
      d.cardHeightFor = cardHeightFor;
      d.anchorX = anchorX;
      d.anchorY = anchorY;
      d.selListEl = selListEl;
      d.selVisible = selVisible;
      d.selDropRect = selDropRect;
      d.selItemNodes = selItemNodes;
      d.selItemMidYs = selItemMidYs;
      d.svgCardGroup = svgCardGroup;
      d.sheetHitbox = sheetHitbox;
      d.lastZone = null;
      d.lastIndex = -1;
    }

    function hitTestSheetInsertIndex(d, ptX, ptY) {
      const { slots, region, existingIndex, hasEmbedded } = d;
      if (slots.length === 0) return 0;

      const isAdding = existingIndex === -1;
      if (region.spotlight_first && slots[0] && slots[0].is_spotlight) {
        const heroCutoff = slots[0].y_pt + slots[0].height_pt * (isAdding ? 0.65 : 0.85);
        if (ptY <= heroCutoff) return 0;
      }

      // 1-card -> 2-column intuitive left/right split when adding a 2nd review
      if (
        isAdding &&
        slots.length === 1 &&
        !region.spotlight_first &&
        !hasEmbedded &&
        region.width_pt >= 310
      ) {
        const inLeftHalf = ptX < region.x_pt + region.width_pt * 0.5;
        const inTopBand = ptY < slots[0].y_pt + slots[0].height_pt * 0.65;
        return inLeftHalf && inTopBand ? 0 : 1;
      }

      const cols = Math.max(1, region.columns || 1);
      const colStride = (region.column_width_pt || region.width_pt) + d.gapPt;
      const hoveredCol = Math.max(
        0,
        Math.min(cols - 1, Math.floor((ptX - region.x_pt + d.gapPt * 0.5) / Math.max(1, colStride)))
      );

      const gridSlots = slots.filter((s) => !s.is_spotlight);
      const colSlots = gridSlots
        .filter((s) => s.col === hoveredCol)
        .sort((a, b) => a.y_pt - b.y_pt);

      if (colSlots.length === 0) {
        return isAdding ? slots.length : Math.max(0, slots.length - 1);
      }

      if (isAdding) {
        for (const s of colSlots) {
          if (ptY <= s.y_pt + s.height_pt * 0.58) {
            return s.index;
          }
        }
        return slots.length;
      }

      // Reordering existing card: pick nearest card center in hovered column (or append to end if well below bottom)
      const bottomSlot = colSlots[colSlots.length - 1];
      if (ptY > bottomSlot.y_pt + bottomSlot.height_pt + 18) {
        return slots.length - 1;
      }
      let bestSlot = colSlots[0];
      let bestDist = Infinity;
      for (const s of colSlots) {
        const cy = s.y_pt + s.height_pt * 0.5;
        const dist = Math.abs(ptY - cy);
        if (dist < bestDist) {
          bestDist = dist;
          bestSlot = s;
        }
      }
      return bestSlot.index;
    }

    function computeSheetHighlightRectPt(d, insertIndex) {
      const { region, gapPt, hasEmbedded, projCols, projColWidthPt, cardHeightFor } = d;
      const projected = d.selectedIds.filter((id) => id !== d.reviewId);
      const clampedIdx = Math.max(0, Math.min(projected.length, insertIndex));
      projected.splice(clampedIdx, 0, d.reviewId);

      let startY = 0;
      let sliceStart = 0;

      if (region.spotlight_first && projected.length > 0) {
        const heroId = projected[0];
        const heroH = cardHeightFor(heroId, true, region.width_pt);
        if (heroId === d.reviewId) {
          return {
            xPt: region.x_pt,
            yPt: region.y_pt,
            wPt: region.width_pt,
            hPt: Math.min(heroH, Math.max(36, d.pageHeightPt - region.y_pt - 16)),
          };
        }
        startY = heroH + gapPt;
        sliceStart = 1;
      }

      const rem = projected.slice(sliceStart);
      const maxUseful = hasEmbedded ? rem.length + 1 : Math.max(1, rem.length);
      const effCols = Math.max(1, Math.min(projCols, maxUseful));
      const colW =
        effCols === projCols
          ? projColWidthPt
          : effCols <= 1
            ? region.width_pt
            : (region.width_pt - (effCols - 1) * gapPt) / effCols;

      const colHeights = new Array(effCols).fill(startY);
      if (hasEmbedded) {
        colHeights[0] = startY + region.embedded_store_card_h_pt + gapPt;
      }

      for (const id of rem) {
        let bestCol = 0;
        for (let c = 1; c < effCols; c++) {
          if (colHeights[c] + 1.0 < colHeights[bestCol]) {
            bestCol = c;
          }
        }
        const h = cardHeightFor(id, false, colW);
        const xPt = region.x_pt + bestCol * (colW + gapPt);
        const yPt = region.y_pt + colHeights[bestCol];
        if (id === d.reviewId) {
          const maxVisY = Math.max(region.y_pt, d.pageHeightPt - 54);
          const safeY = Math.min(yPt, maxVisY);
          const safeH = Math.min(h, Math.max(36, d.pageHeightPt - safeY - 14));
          return { xPt, yPt: safeY, wPt: colW, hPt: safeH };
        }
        colHeights[bestCol] += h + gapPt;
      }

      return {
        xPt: region.x_pt,
        yPt: region.y_pt,
        wPt: projColWidthPt,
        hPt: cardHeightFor(d.reviewId, false, projColWidthPt),
      };
    }

    function updateDragFrame() {
      rafId = 0;
      if (!drag || !drag.started) return;

      const x = drag.lastX;
      const y = drag.lastY;

      // 1. Move empty floating frame via GPU composite transform only
      ghostFrameEl.style.transform = `translate3d(${Math.round(x - drag.anchorX)}px, ${Math.round(y - drag.anchorY)}px, 0)`;

      // 2. Hit-test cached regions (zero getBoundingClientRect calls!)
      const sr = drag.sheetRect;
      const pad = drag.sourceKind === "sheet" ? 0 : 22;
      let nextZone = null;
      let nextIndex = -1;

      if (
        x >= sr.left - pad &&
        x <= sr.right + pad &&
        y >= sr.top - pad &&
        y <= sr.bottom + pad
      ) {
        nextZone = "sheet";
        const ptX = (x - sr.left) / drag.pxPerPt;
        const ptY = (y - sr.top) / drag.pxPerPt;
        nextIndex = hitTestSheetInsertIndex(drag, ptX, ptY);
      } else if (drag.sourceKind === "sheet") {
        // Dragging a review off the main page in any direction removes it on drop
        nextZone = "remove";
        nextIndex = -1;
      } else if (
        drag.selVisible &&
        drag.selDropRect &&
        x >= drag.selDropRect.left &&
        x <= drag.selDropRect.right &&
        y >= drag.selDropRect.top &&
        y <= drag.selDropRect.bottom
      ) {
        nextZone = "selected_list";
        let idx = drag.selItemMidYs.length;
        for (let i = 0; i < drag.selItemMidYs.length; i++) {
          if (y < drag.selItemMidYs[i]) {
            idx = i;
            break;
          }
        }
        nextIndex = idx;
      }

      // 3. Only mutate drop-target indicator DOM when target zone or slot index changes!
      if (nextZone === drag.lastZone && nextIndex === drag.lastIndex) {
        return;
      }
      const prevZone = drag.lastZone;
      drag.lastZone = nextZone;
      drag.lastIndex = nextIndex;

      if ((nextZone === "remove") !== (prevZone === "remove")) {
        const isRem = nextZone === "remove";
        ghostFrameEl.classList.toggle("is-removing", isRem);
        if (isRem) {
          ghostRemoveBadgeEl.textContent = t("drag.removeBadge");
        }
        ghostRemoveBadgeEl.hidden = !isRem;
      }

      if (nextZone === "sheet") {
        if (leftSlotFrameEl.parentElement) leftSlotFrameEl.remove();
        const rectPt = computeSheetHighlightRectPt(drag, nextIndex);
        const pxX = Math.round(rectPt.xPt * drag.pxPerPt);
        const pxY = Math.round(rectPt.yPt * drag.pxPerPt);
        const pxW = Math.max(40, Math.round(rectPt.wPt * drag.pxPerPt));
        const pxH = Math.max(28, Math.round(rectPt.hPt * drag.pxPerPt));

        sheetHighlightEl.style.width = `${pxW}px`;
        sheetHighlightEl.style.height = `${pxH}px`;
        sheetHighlightEl.style.transform = `translate3d(${pxX}px, ${pxY}px, 0)`;
        sheetHighlightBadgeEl.textContent = t("drag.slotBadge", { num: nextIndex + 1 });
        sheetHighlightEl.hidden = false;
      } else if (nextZone === "selected_list" && drag.selListEl) {
        sheetHighlightEl.hidden = true;
        const refNode = drag.selItemNodes[nextIndex] || null;
        drag.selListEl.insertBefore(leftSlotFrameEl, refNode);
      } else {
        sheetHighlightEl.hidden = true;
        if (leftSlotFrameEl.parentElement) leftSlotFrameEl.remove();
      }
    }

    function finishDrag(commit) {
      if (!drag) return;
      const d = drag;
      drag = null;
      if (rafId) {
        cancelAnimationFrame(rafId);
        rafId = 0;
      }

      if (!d.started) return;

      ghostFrameEl.hidden = true;
      ghostFrameEl.classList.remove("is-removing");
      ghostRemoveBadgeEl.hidden = true;
      sheetHighlightEl.hidden = true;
      if (leftSlotFrameEl.parentElement) leftSlotFrameEl.remove();
      d.sourceEl.classList.remove("is-drag-source");
      if (d.svgCardGroup) d.svgCardGroup.classList.remove("is-drag-source-svg");
      if (d.sheetHitbox) d.sheetHitbox.classList.remove("is-drag-source");
      document.body.classList.remove("is-dragging-review");

      if (!commit || !d.lastZone || !state.workspace) {
        return;
      }

      const curIds = [...state.workspace.active_tab.selected_review_ids];
      if (d.lastZone === "remove") {
        const nextIds = curIds.filter((id) => id !== d.reviewId);
        if (nextIds.length !== curIds.length) {
          updateActiveTab({ selected_review_ids: nextIds });
        }
        return;
      }

      if (d.lastIndex < 0) {
        return;
      }

      const nextIds = curIds.filter((id) => id !== d.reviewId);
      const targetIdx = Math.max(0, Math.min(nextIds.length, d.lastIndex));
      nextIds.splice(targetIdx, 0, d.reviewId);

      const unchanged =
        nextIds.length === curIds.length && nextIds.every((id, i) => id === curIds[i]);
      if (!unchanged) {
        updateActiveTab({ selected_review_ids: nextIds });
      }
    }

    document.addEventListener("pointerdown", (e) => {
      if (e.button !== 0 || !state.workspace) return;
      if (e.target.closest("button, select, input, textarea, a")) return;

      const sheetHit = e.target.closest(".sheet-card-hitbox[data-review-id]");
      const listItem = sheetHit ? null : e.target.closest(".review-item[data-review-id]");
      const sourceEl = sheetHit || listItem;
      if (!sourceEl) return;

      const sel = window.getSelection && window.getSelection();
      if (sel && sel.rangeCount > 0) {
        sel.removeAllRanges();
      }

      const reviewId = Number(sourceEl.dataset.reviewId);
      if (!reviewId || !state.reviewById.has(reviewId)) return;

      drag = {
        pointerId: e.pointerId,
        reviewId,
        sourceKind: sheetHit
          ? "sheet"
          : sourceEl.dataset.section === "selected"
            ? "selected"
            : "candidate",
        sourceEl,
        startX: e.clientX,
        startY: e.clientY,
        lastX: e.clientX,
        lastY: e.clientY,
        started: false,
      };
    });

    document.addEventListener("pointermove", (e) => {
      if (!drag || e.pointerId !== drag.pointerId) return;
      drag.lastX = e.clientX;
      drag.lastY = e.clientY;

      if (!drag.started) {
        if (Math.hypot(e.clientX - drag.startX, e.clientY - drag.startY) < 6) {
          return;
        }
        drag.started = true;
        suppressNextClick = true;
        prepareActiveDragSession(drag);
      }

      if (!rafId) {
        rafId = requestAnimationFrame(updateDragFrame);
      }
    });

    document.addEventListener("pointerup", (e) => {
      if (!drag || e.pointerId !== drag.pointerId) return;
      finishDrag(true);
    });

    document.addEventListener("pointercancel", (e) => {
      if (!drag || e.pointerId !== drag.pointerId) return;
      finishDrag(false);
    });

    document.addEventListener("keydown", (e) => {
      if (e.key === "Escape" && drag && drag.started) {
        suppressNextClick = false;
        finishDrag(false);
      }
    });
  }

  function readFileAsBase64(file) {
    return new Promise((resolve, reject) => {
      const reader = new FileReader();
      reader.onload = () => {
        const res = String(reader.result || "");
        const commaIdx = res.indexOf(",");
        resolve(commaIdx >= 0 ? res.slice(commaIdx + 1) : res);
      };
      reader.onerror = () => reject(new Error("Could not read local file."));
      reader.readAsDataURL(file);
    });
  }

  function base64ToBytes(bytesB64) {
    const bin = atob(bytesB64);
    const bytes = new Uint8Array(bin.length);
    for (let i = 0; i < bin.length; i++) {
      bytes[i] = bin.charCodeAt(i);
    }
    return bytes;
  }

  function triggerBrowserDownload(bytesB64, mimeType, fileName) {
    const bytes = base64ToBytes(bytesB64);
    const blob = new Blob([bytes], { type: mimeType });
    const url = URL.createObjectURL(blob);
    const a = document.createElement("a");
    a.href = url;
    a.download = fileName;
    document.body.appendChild(a);
    a.click();
    a.remove();
    setTimeout(() => URL.revokeObjectURL(url), 5000);
  }

  async function exportDocument(target, format, extraOpts = {}) {
    if (!state.workspace) return false;
    const fit = state.workspace.render.fit_report;
    if (target === "main_poster" && !fit.fits_on_single_page) {
      const proceed = window.confirm(t("export.confirmOverflow"));
      if (!proceed) return false;
    }

    const isTauriDesktop = Boolean(window.__TAURI__?.core?.invoke);
    const reqBody = {
      platform: state.platform,
      tab_id: state.workspace.active_tab.id,
      target,
      format,
    };
    if (extraOpts.qrMode) reqBody.qr_mode = extraOpts.qrMode;
    if (extraOpts.qrShape) reqBody.qr_shape = extraOpts.qrShape;

    try {
      if (isTauriDesktop) {
        const res = await apiCall("POST", "/api/export", {
          ...reqBody,
          prompt_save_dialog: true,
        });
        if (res.cancelled) return false;
        state.lastExportDir = res.saved_dir || res.exports_dir || null;
        showToast(t("export.saved", { file: res.file_name, path: res.saved_path }), true);
        return true;
      }

      // Standalone browser mode: generate bytes without silently dumping into an app folder
      const res = await apiCall("POST", "/api/export", {
        ...reqBody,
        prompt_save_dialog: false,
        save_to_disk: false,
      });

      if (typeof window.showSaveFilePicker === "function") {
        try {
          const isSvg = format === "svg";
          const handle = await window.showSaveFilePicker({
            suggestedName: res.file_name,
            types: [
              {
                description: isSvg ? "SVG Vector Image" : "PDF Document",
                accept: { [res.mime_type]: [isSvg ? ".svg" : ".pdf"] },
              },
            ],
          });
          const writable = await handle.createWritable();
          await writable.write(base64ToBytes(res.bytes_b64));
          await writable.close();
          showToast(t("export.savedBrowser", { file: handle.name || res.file_name }), false);
          return true;
        } catch (pickerErr) {
          if (pickerErr && pickerErr.name === "AbortError") {
            return false;
          }
        }
      }

      triggerBrowserDownload(res.bytes_b64, res.mime_type, res.file_name);
      showToast(t("export.savedBrowser", { file: res.file_name }), false);
      return true;
    } catch (err) {
      showToast(t("export.failed", { err }));
      return false;
    }
  }

  function syncQrExportModeSelection() {
    const radios = document.querySelectorAll('input[name="qr-card-mode"]');
    for (const radio of radios) {
      const isSelected = radio.value === state.qrExportMode;
      radio.checked = isSelected;
      const card = radio.closest(".qr-option-card");
      if (card) card.classList.toggle("is-selected", isSelected);
    }
  }

  async function refreshQrExportModalPreviews() {
    if (!state.workspace) return;
    const shape = state.qrExportShape || "portrait";
    try {
      const data = await apiCall(
        "GET",
        `/api/qr-card/previews?platform=${encodeURIComponent(state.platform)}&shape=${encodeURIComponent(shape)}`
      );
      const readEl = document.getElementById("qr-modal-preview-read");
      const leaveEl = document.getElementById("qr-modal-preview-leave");
      const bothEl = document.getElementById("qr-modal-preview-both");
      if (readEl) readEl.innerHTML = data.read_svg || "";
      if (leaveEl) leaveEl.innerHTML = data.leave_svg || "";
      if (bothEl) bothEl.innerHTML = data.both_svg || "";
    } catch (err) {
      showToast(t("export.failed", { err }));
    }
  }

  async function openQrExportModal() {
    if (!state.workspace) return;
    const layout = state.workspace.active_tab?.layout || {};
    if (layout.show_qr_on_main && layout.show_read_qr_on_main) {
      state.qrExportMode = "both";
    } else if (layout.show_read_qr_on_main && !layout.show_qr_on_main) {
      state.qrExportMode = "read";
    } else {
      state.qrExportMode = "leave";
    }
    const shapeSelect = document.getElementById("select-qr-card-shape");
    if (shapeSelect) {
      shapeSelect.value = state.qrExportShape || "portrait";
    }
    syncQrExportModeSelection();
    const dlg = document.getElementById("dialog-export-qr");
    if (dlg) {
      dlg.showModal();
    }
    await refreshQrExportModalPreviews();
  }

  function syncGuideModalHeader() {
    const isGoogle = state.platform === "google_maps";
    document.getElementById("guide-platform-eyebrow").textContent = isGoogle
      ? t("guide.eyebrowGoogle")
      : t("guide.eyebrowTa");
    document.getElementById("guide-panel-google").hidden = !isGoogle;
    document.getElementById("guide-panel-tripadvisor").hidden = isGoogle;
    if (state.workspace) {
      syncStoreModalModeOptions();
      document.getElementById("select-store-mode").value = state.workspace.profile.mode;
      const callout = document.getElementById("guide-demo-callout");
      if (callout) {
        callout.hidden = state.workspace.profile.mode === "live";
      }
    }
  }

  function openGuideModal() {
    syncGuideModalHeader();
    document.getElementById("dialog-guide").showModal();
  }

  function syncStoreModalModeOptions() {
    if (!state.workspace) return;
    const p = state.workspace.profile;
    const modeSelect = document.getElementById("select-store-mode");
    const liveOpt = modeSelect.querySelector('option[value="live"]');
    liveOpt.disabled = !p.has_live_reviews;
    liveOpt.textContent = p.has_live_reviews
      ? t("store.modeLiveReady", { count: p.live_review_count })
      : t("store.modeLiveLocked");
  }

  function openStoreModal() {
    if (!state.workspace) return;
    document.getElementById("select-ui-lang").value = getLang();
    state.uiScaleBeforeModal = getSavedUiScale();
    document.getElementById("select-ui-scale").value = String(state.uiScaleBeforeModal);

    document.getElementById("dialog-store").showModal();
  }

  function openEditStoreInfoModal() {
    if (!state.workspace) return;
    const p = state.workspace.profile;
    const nameInput = document.getElementById("input-edit-store-name");
    nameInput.value = p.store_name || "";
    document.getElementById("input-edit-store-subtitle").value = p.store_subtitle || "";
    document.getElementById("input-edit-store-subscript").value = p.store_subscript || "";
    document.getElementById("dialog-edit-store-info").showModal();
    nameInput.focus();
    nameInput.select();
  }

  function openEditQrModal(focusTarget = "leave") {
    if (!state.workspace) return;
    const p = state.workspace.profile;
    const qrInput = document.getElementById("input-edit-qr-url");
    const readQrInput = document.getElementById("input-edit-read-qr-url");
    qrInput.value = p.review_qr_url || "";
    readQrInput.value = p.read_reviews_qr_url || "";
    document.getElementById("dialog-edit-qr").showModal();
    const targetInput = focusTarget === "read" ? readQrInput : qrInput;
    targetInput.focus();
    targetInput.select();
  }

  function syncActivationModalBanner() {
    if (!state.workspace) return;
    const act = state.workspace.activation;
    const banner = document.getElementById("activation-modal-banner");
    const clearBtn = document.getElementById("btn-clear-activation");

    if (act.unlocked) {
      banner.textContent = t("act.bannerActive", {
        label: formatActivationLabel(act.label),
        model: act.model,
      });
      clearBtn.hidden = false;
    } else {
      banner.textContent =
        act.available_slots_count > 0
          ? t("act.bannerWithSlots", { model: act.model })
          : t("act.bannerNoSlots");
      clearBtn.hidden = true;
    }
  }

  function openActivationModal() {
    if (!state.workspace) return;
    syncActivationModalBanner();
    document.getElementById("input-activation-code").value = "";
    document.getElementById("dialog-activation").showModal();
  }

  function renderTesterResults(tr) {
    state.lastTesterResult = tr;
    document.getElementById("tester-lang-readout").textContent = t("tester.langSummary", {
      name: formatLangName(tr.detected_lang, tr.detected_lang_name),
      code: tr.detected_lang.toUpperCase(),
      words: tr.word_count,
    });

    const presetsRow = document.getElementById("tester-presets-row");
    presetsRow.replaceChildren();
    const presets = [
      [t("tester.presetBest"), tr.preset_scores?.best_overall],
      [t("tester.presetShort"), tr.preset_scores?.short_punchy],
      [t("tester.presetDetailed"), tr.preset_scores?.detailed_stories],
    ];
    for (const [label, val] of presets) {
      const box = document.createElement("div");
      box.className = "preset-score-box";
      const lEl = document.createElement("span");
      lEl.className = "preset-score-label";
      lEl.textContent = label;
      const vEl = document.createElement("span");
      vEl.className = "preset-score-val";
      vEl.textContent = typeof val === "number" ? `${val.toFixed(1)}%` : "—";
      box.append(lEl, vEl);
      presetsRow.appendChild(box);
    }

    const grid = document.getElementById("tester-queries-grid");
    grid.replaceChildren();
    for (const q of tr.queries || []) {
      const card = document.createElement("div");
      card.className = "query-card";

      const head = document.createElement("div");
      head.className = "query-card-head";
      const title = document.createElement("span");
      title.className = "query-card-title";
      title.textContent = q.title;
      const badge = document.createElement("span");
      badge.className = "jev-score-chip";
      badge.textContent = t("tester.confBadge", {
        score: (q.normalized_score * 100).toFixed(1),
        conf: (q.confidence * 100).toFixed(0),
      });
      head.append(title, badge);

      const probList = document.createElement("div");
      probList.className = "query-prob-list";
      const maxP = Math.max(...q.levels.map((l) => l.probability), 0);
      for (const lvl of q.levels) {
        const pct = (lvl.probability * 100).toFixed(1);
        const row = document.createElement("div");
        row.className = `prob-row${lvl.probability >= maxP && maxP > 0 ? " is-winner" : ""}`;
        const rHead = document.createElement("div");
        rHead.className = "prob-row-head";
        const lSpan = document.createElement("span");
        lSpan.textContent = lvl.label;
        const pSpan = document.createElement("span");
        pSpan.textContent = `${pct}%`;
        rHead.append(lSpan, pSpan);

        const track = document.createElement("div");
        track.className = "prob-bar-track";
        const fill = document.createElement("div");
        fill.className = "prob-bar-fill";
        fill.style.setProperty("--prob-pct", `${pct}%`);
        track.appendChild(fill);

        row.append(rHead, track);
        probList.appendChild(row);
      }

      card.append(head, probList);
      grid.appendChild(card);
    }

    document.getElementById("tester-raw-req").textContent = JSON.stringify(tr.request_payload, null, 2);
    document.getElementById("tester-raw-resp").textContent = JSON.stringify(tr.raw_response, null, 2);
    document.getElementById("tester-results-container").hidden = false;
  }

  function wireEvents() {
    // Platform switcher
    document.getElementById("btn-platform-google").addEventListener("click", () => {
      if (state.platform !== "google_maps") loadWorkspace("google_maps");
    });
    document.getElementById("btn-platform-tripadvisor").addEventListener("click", () => {
      if (state.platform !== "tripadvisor") loadWorkspace("tripadvisor");
    });

    // Header modals: Store pill selects/connects store; Settings cog opens app preferences
    document.getElementById("btn-store-status").addEventListener("click", openGuideModal);
    document.getElementById("btn-open-store-settings").addEventListener("click", openStoreModal);
    document.getElementById("btn-open-activation").addEventListener("click", openActivationModal);

    // Switch active store mode (Demo vs Verified Live Store) directly inside the Store modal
    document.getElementById("select-store-mode").addEventListener("change", async (e) => {
      if (!state.workspace) return;
      const nextMode = e.target.value;
      if (nextMode === state.workspace.profile.mode) return;
      try {
        const ws = await apiCall("PUT", "/api/store", {
          platform: state.platform,
          tab_id: state.workspace.active_tab.id,
          mode: nextMode,
        });
        applyWorkspacePayload(ws);
        syncGuideModalHeader();
        showToast(t("toast.storeSaved"));
      } catch (err) {
        syncGuideModalHeader();
        showToast(`${err}`);
      }
    });

    // Selection Tabs CRUD (New & Rename are inline on the tab strip)
    document.getElementById("btn-dup-tab").addEventListener("click", async () => {
      if (!state.workspace) return;
      try {
        await flushPendingFilterPersist();
        const ws = await apiCall("POST", "/api/tabs", {
          platform: state.platform,
          duplicate_from_id: state.workspace.active_tab.id,
        });
        applyWorkspacePayload(ws);
      } catch (err) {
        showToast(t("toast.tabDupFailed", { err }));
      }
    });

    document.getElementById("btn-delete-tab").addEventListener("click", async () => {
      if (!state.workspace) return;
      const cur = state.workspace.active_tab;
      if (!window.confirm(t("tabs.confirmDelete", { name: cur.name }))) return;
      try {
        await flushPendingFilterPersist();
        const ws = await apiCall("DELETE", "/api/tabs", { id: cur.id });
        applyWorkspacePayload(ws);
      } catch (err) {
        showToast(t("toast.tabDeleteFailed", { err }));
      }
    });

    // Delegated instant click handler on Language & Flag Filter Pills
    document.getElementById("lang-pills-row").addEventListener("click", (e) => {
      const pill = e.target.closest(".lang-pill");
      if (!pill || !state.workspace || !state.workspace.active_tab) return;
      const f = state.workspace.active_tab.filters;
      const code = pill.dataset.langCode || "";
      if (!code) {
        if (!f.languages || f.languages.length === 0) return;
        applyFiltersLocally({ ...f, languages: [] });
        return;
      }
      const current = Array.isArray(f.languages) ? f.languages : [];
      const nextLangs = current.includes(code)
        ? current.filter((c) => c !== code)
        : [...current, code];
      applyFiltersLocally({ ...f, languages: nextLangs });
    });

    // Delegated event listeners for review lists (eliminates hundreds of per-card closures)
    const handleReviewListClick = (e) => {
      const actionBtn = e.target.closest("button[data-action]");
      if (actionBtn) {
        const action = actionBtn.dataset.action;
        if (action === "load-more-candidates") {
          appendNextCandidateBatch(CANDIDATE_BATCH_SIZE);
          return;
        }
        if (action === "pick-group") {
          const topIds = (actionBtn.dataset.topIds || "")
            .split(",")
            .map(Number)
            .filter(Boolean);
          updateActiveTab({ selected_review_ids: topIds });
          return;
        }
        const li = actionBtn.closest(".review-item[data-review-id]");
        if (!li) return;
        const revId = Number(li.dataset.reviewId);
        if (action === "toggle-expand") {
          e.stopPropagation();
          toggleReviewExpanded(revId);
        } else if (action === "toggle-pick") {
          const isPicked = actionBtn.getAttribute("aria-pressed") === "true";
          toggleReviewSelection(revId, !isPicked);
        } else if (action === "remove") {
          toggleReviewSelection(revId, false);
        } else if (action === "move-first") {
          moveSelectedReviewToIndex(Number(li.dataset.selectedIndex), 0);
        } else if (action === "move-up") {
          moveSelectedReview(Number(li.dataset.selectedIndex), -1);
        } else if (action === "move-down") {
          moveSelectedReview(Number(li.dataset.selectedIndex), 1);
        }
        return;
      }

      if (e.target.closest("button, select, input, a")) return;
      const bodyWrap = e.target.closest(".rev-body-wrap.is-expandable");
      if (bodyWrap) {
        const li = bodyWrap.closest(".review-item[data-review-id]");
        if (li) {
          toggleReviewExpanded(Number(li.dataset.reviewId));
        }
      }
    };

    const handleReviewListChange = (e) => {
      const sel = e.target.closest("select.lang-tag-select");
      if (!sel) return;
      const li = sel.closest(".review-item[data-review-id]");
      if (!li) return;
      handleReviewLangTagChange(Number(li.dataset.reviewId), sel.value);
    };

    const selListEl = document.getElementById("selected-reviews-list");
    const candListEl = document.getElementById("candidate-reviews-list");
    selListEl.addEventListener("click", handleReviewListClick);
    selListEl.addEventListener("change", handleReviewListChange);
    candListEl.addEventListener("click", handleReviewListClick);
    candListEl.addEventListener("change", handleReviewListChange);

    if (typeof IntersectionObserver === "function") {
      const leftPane = document.querySelector(".left-pane");
      candidateScrollObserver = new IntersectionObserver(
        (entries) => {
          if (entries.some((en) => en.isIntersecting)) {
            appendNextCandidateBatch(CANDIDATE_BATCH_SIZE);
          }
        },
        { root: leftPane || null, rootMargin: "360px 0px" }
      );
      candidateScrollObserver.observe(candidateSentinelLi);
    }

    // Filters (instant local filtering + debounced background persistence)
    document.getElementById("select-min-rating").addEventListener("change", (e) => {
      const f = state.workspace.active_tab.filters;
      applyFiltersLocally({ ...f, min_rating: Number(e.target.value) });
    });

    document.getElementById("select-date-preset").addEventListener("change", (e) => {
      const f = state.workspace.active_tab.filters;
      const preset = e.target.value;
      document.getElementById("custom-dates-row").hidden = preset !== "custom";
      applyFiltersLocally({ ...f, date_preset: preset });
    });

    document.getElementById("input-date-from").addEventListener("change", (e) => {
      const f = state.workspace.active_tab.filters;
      applyFiltersLocally({ ...f, date_from: e.target.value || null });
    });

    document.getElementById("input-date-to").addEventListener("change", (e) => {
      const f = state.workspace.active_tab.filters;
      applyFiltersLocally({ ...f, date_to: e.target.value || null });
    });

    document.getElementById("select-ranking-preset").addEventListener("change", (e) => {
      const f = state.workspace.active_tab.filters;
      applyFiltersLocally({ ...f, ranking_preset: e.target.value });
    });

    const runJevScoring = async () => {
      if (!state.workspace) return;
      if (!state.workspace.activation.unlocked) {
        openActivationModal();
        return;
      }
      await flushPendingFilterPersist();
      const btn = document.getElementById("btn-run-jev");
      const specPrompt = document.getElementById("input-specialty-prompt").value.trim();
      btn.disabled = true;
      btn.textContent = t("filters.runJevBusy");
      try {
        // Persist specialty prompt on tab filters if changed
        if (specPrompt !== (state.workspace.active_tab.filters.specialty_prompt || "")) {
          await apiCall("PUT", "/api/tabs", {
            ...state.workspace.active_tab,
            filters: {
              ...state.workspace.active_tab.filters,
              specialty_prompt: specPrompt,
            },
          });
        }
        const activeLangs = state.workspace.active_tab.filters.languages || [];
        const ws = await apiCall("POST", "/api/jev/score", {
          platform: state.platform,
          tab_id: state.workspace.active_tab.id,
          specialty_prompt: specPrompt,
          languages: activeLangs,
          force_rescore: false,
        });
        applyWorkspacePayload(ws);
        const rep = ws.score_report;
        if (rep) {
          const scopeLabel =
            activeLangs.length > 0 ? activeLangs.join(", ").toUpperCase() : t("toast.allLanguages");
          showToast(
            t("toast.jevScored", {
              scope: scopeLabel,
              evaluated: rep.evaluated_count,
              cached: rep.cached_skipped_count,
            })
          );
        }
      } catch (err) {
        showToast(`${err}`);
      } finally {
        btn.disabled = false;
        if (state.workspace) {
          updateRunJevButtonLabel(
            state.workspace.active_tab.filters,
            state.workspace.language_counts
          );
        } else {
          btn.textContent = t("filters.runJev");
        }
      }
    };

    document.getElementById("btn-run-jev").addEventListener("click", runJevScoring);
    document.getElementById("btn-apply-specialty").addEventListener("click", async () => {
      if (!state.workspace) return;
      const specPrompt = document.getElementById("input-specialty-prompt").value.trim();
      applyFiltersLocally({
        ...state.workspace.active_tab.filters,
        specialty_prompt: specPrompt,
      });
      await flushPendingFilterPersist();
      if (specPrompt && state.workspace.activation.unlocked) {
        await runJevScoring();
      }
    });

    // Quick pick / clear
    document.getElementById("btn-pick-top4").addEventListener("click", () => {
      if (!state.workspace) return;
      const top4 = state.workspace.ranked_reviews.slice(0, 4).map((r) => r.id);
      updateActiveTab({ selected_review_ids: top4 });
    });

    document.getElementById("btn-clear-selected").addEventListener("click", () => {
      updateActiveTab({ selected_review_ids: [] });
    });

    // Preview mode switch (Main Poster vs Separate QR Card)
    const setPreviewMode = (mode) => {
      state.previewMode = mode;
      syncPreviewModeButtons();
      if (state.workspace) {
        renderPreviewSvg(state.workspace.render);
      }
    };

    document.getElementById("btn-view-poster").addEventListener("click", () => {
      setPreviewMode("main_poster");
    });

    document.getElementById("btn-view-qrcard").addEventListener("click", () => {
      setPreviewMode("qr_card");
    });

    // Expanded Full-Window Preview controls (no export needed)
    document.getElementById("btn-expand-preview").addEventListener("click", openExpandedPreview);
    document.getElementById("btn-expand-mode-poster").addEventListener("click", () => {
      setPreviewMode("main_poster");
    });
    document.getElementById("btn-expand-mode-qrcard").addEventListener("click", () => {
      setPreviewMode("qr_card");
    });

    const stepExpandZoom = (delta) => {
      const current = state.expandZoom === "fit" ? 1 : state.expandZoom;
      const next = Math.min(2.5, Math.max(0.5, Math.round((current + delta) * 4) / 4));
      state.expandZoom = Math.abs(next - 1) < 0.01 ? "fit" : next;
      fitExpandedPreviewSvg();
    };
    document.getElementById("btn-expand-zoom-in").addEventListener("click", () => stepExpandZoom(0.25));
    document.getElementById("btn-expand-zoom-out").addEventListener("click", () => stepExpandZoom(-0.25));
    document.getElementById("btn-expand-zoom-fit").addEventListener("click", () => {
      state.expandZoom = "fit";
      fitExpandedPreviewSvg();
    });

    // Layout controls
    document.getElementById("select-template").addEventListener("change", (e) => {
      updateActiveTab({
        layout: { ...state.workspace.active_tab.layout, template: e.target.value },
      });
    });

    document.getElementById("select-page-format").addEventListener("change", (e) => {
      updateActiveTab({
        layout: { ...state.workspace.active_tab.layout, page_format: e.target.value },
      });
    });

    document.getElementById("select-orientation").addEventListener("change", (e) => {
      updateActiveTab({
        layout: { ...state.workspace.active_tab.layout, orientation: e.target.value },
      });
    });

    document.getElementById("select-header-size").addEventListener("change", (e) => {
      updateActiveTab({
        layout: { ...state.workspace.active_tab.layout, header_size: e.target.value },
      });
    });

    document.getElementById("check-auto-fit").addEventListener("change", (e) => {
      const l = state.workspace.active_tab.layout;
      updateActiveTab({
        layout: {
          ...l,
          font_mode: e.target.checked ? "auto_fit" : "manual",
          manual_font_pt: Number(document.getElementById("range-font-pt").value) || 11.5,
        },
      });
    });

    document.getElementById("range-font-pt").addEventListener("input", (e) => {
      document.getElementById("font-pt-readout").textContent = `${Number(e.target.value).toFixed(1)} pt`;
    });

    document.getElementById("range-font-pt").addEventListener("change", (e) => {
      const l = state.workspace.active_tab.layout;
      updateActiveTab({
        layout: {
          ...l,
          font_mode: "manual",
          manual_font_pt: Number(e.target.value),
        },
      });
    });

    document.getElementById("check-show-qr").addEventListener("change", (e) => {
      updateActiveTab({
        layout: { ...state.workspace.active_tab.layout, show_qr_on_main: e.target.checked },
      });
    });

    document.getElementById("check-show-read-qr").addEventListener("change", (e) => {
      updateActiveTab({
        layout: { ...state.workspace.active_tab.layout, show_read_qr_on_main: e.target.checked },
      });
    });

    document.getElementById("check-show-flags").addEventListener("change", (e) => {
      updateActiveTab({
        layout: { ...state.workspace.active_tab.layout, show_language_flags: e.target.checked },
      });
    });

    // Collapsible Left-Pane Sections (Filters & Selected Reviews)
    const wireSectionCollapse = (btnId, bodyId, opts = {}) => {
      const btn = document.getElementById(btnId);
      const body = document.getElementById(bodyId);
      if (!btn || !body) return;
      const card = btn.closest(".pane-card");
      const isHeadingToggle = btn.classList.contains("section-heading-toggle");

      const applyState = (isOpen, persist) => {
        body.hidden = !isOpen;
        btn.setAttribute("aria-expanded", isOpen ? "true" : "false");
        if (!isHeadingToggle) {
          btn.textContent = isOpen ? "▾" : "▸";
        }
        if (card) {
          card.classList.toggle("is-collapsed", !isOpen);
        }
        if (persist && opts.storageKey) {
          try {
            localStorage.setItem(opts.storageKey, isOpen ? "0" : "1");
          } catch (_e) {
            // Ignore storage restrictions
          }
        }
        if (isOpen && typeof opts.onExpand === "function") {
          opts.onExpand();
        }
      };

      if (opts.storageKey) {
        try {
          if (localStorage.getItem(opts.storageKey) === "1") {
            applyState(false, false);
          }
        } catch (_e) {
          // Ignore storage restrictions
        }
      }

      btn.addEventListener("click", () => {
        applyState(body.hidden, true);
      });
    };
    wireSectionCollapse("btn-toggle-filters", "filters-grid-body");
    wireSectionCollapse("btn-toggle-selected", "selected-section-body", {
      storageKey: "mbr_selected_collapsed",
      onExpand: () => {
        syncTruncationControls(document.getElementById("selected-reviews-list"));
      },
    });

    document.getElementById("check-owner-replies").addEventListener("change", (e) => {
      updateActiveTab({
        layout: { ...state.workspace.active_tab.layout, show_owner_replies: e.target.checked },
      });
    });

    document.getElementById("check-google-trans").addEventListener("change", (e) => {
      updateActiveTab({
        layout: { ...state.workspace.active_tab.layout, use_google_translation: e.target.checked },
      });
    });

    // Export actions
    document
      .getElementById("btn-export-poster-pdf")
      .addEventListener("click", () => exportDocument("main_poster", "pdf"));
    document
      .getElementById("btn-export-poster-svg")
      .addEventListener("click", () => exportDocument("main_poster", "svg"));
    document
      .getElementById("btn-open-export-qr")
      .addEventListener("click", () => openQrExportModal());

    // Export QR Card modal events
    document.getElementById("select-qr-card-shape").addEventListener("change", (e) => {
      state.qrExportShape = e.target.value;
      refreshQrExportModalPreviews();
    });
    for (const radio of document.querySelectorAll('input[name="qr-card-mode"]')) {
      radio.addEventListener("change", (e) => {
        if (e.target.checked) {
          state.qrExportMode = e.target.value;
          syncQrExportModeSelection();
        }
      });
    }
    document.getElementById("btn-qr-modal-edit-links").addEventListener("click", () => {
      openEditQrModal(state.qrExportMode === "read" ? "read" : "leave");
    });
    document.getElementById("btn-qr-modal-export-pdf").addEventListener("click", async () => {
      const saved = await exportDocument("qr_card", "pdf", {
        qrMode: state.qrExportMode,
        qrShape: state.qrExportShape,
      });
      if (saved) {
        document.getElementById("dialog-export-qr").close();
      }
    });
    document.getElementById("btn-qr-modal-export-svg").addEventListener("click", async () => {
      const saved = await exportDocument("qr_card", "svg", {
        qrMode: state.qrExportMode,
        qrShape: state.qrExportShape,
      });
      if (saved) {
        document.getElementById("dialog-export-qr").close();
      }
    });

    document.getElementById("btn-toast-open-folder").addEventListener("click", async () => {
      try {
        await apiCall("POST", "/api/exports/open-folder", {
          folder_path: state.lastExportDir || undefined,
        });
      } catch (err) {
        showToast(`${err}`);
      }
    });

    // Interactive Jev Query Testing Environment
    let offlineDetectTimer = null;

    const refreshTesterOfflineDetection = async () => {
      const txt = document.getElementById("textarea-tester-input").value;
      const langOut = document.getElementById("tester-lang-readout");
      const transOut = document.getElementById("tester-trans-readout");
      if (!txt.trim()) {
        langOut.textContent = "—";
        transOut.textContent = "";
        return;
      }
      try {
        const res = await apiCall("POST", "/api/jev/test", {
          platform: state.platform,
          custom_text: txt,
          rating: Number(document.getElementById("select-tester-rating").value) || 5,
          run_live_jev: false,
        });
        const tr = res.test_result;
        langOut.textContent = t("tester.langSummary", {
          name: formatLangName(tr.detected_lang, tr.detected_lang_name),
          code: tr.detected_lang.toUpperCase(),
          words: tr.word_count,
        });
        transOut.textContent = tr.translated_text ? t("tester.transFound") : t("tester.transNone");
      } catch (_err) {
        langOut.textContent = "—";
      }
    };

    const populateTesterReviewPicker = () => {
      const sel = document.getElementById("select-tester-review");
      sel.replaceChildren();
      const list = state.workspace?.all_reviews_summary || [];
      for (const r of list) {
        const opt = document.createElement("option");
        opt.value = String(r.id);
        const snippet = (r.original_text || "").slice(0, 68);
        opt.textContent = `[${(r.detected_lang || "und").toUpperCase()} · ${Number(r.rating).toFixed(1)}] ${r.author_name}: ${snippet}${r.original_text.length > 68 ? "…" : ""}`;
        sel.appendChild(opt);
      }
    };

    const loadSelectedReviewIntoTester = () => {
      const selId = Number(document.getElementById("select-tester-review").value);
      const list = state.workspace?.all_reviews_summary || [];
      const found = list.find((r) => r.id === selId);
      if (!found) return;
      document.getElementById("textarea-tester-input").value = found.original_text || "";
      document.getElementById("select-tester-rating").value = String(Math.round(found.rating || 5));
      refreshTesterOfflineDetection();
    };

    const openJevTesterModal = () => {
      populateTesterReviewPicker();
      state.lastTesterResult = null;
      document.getElementById("tester-results-container").hidden = true;
      document.getElementById("input-tester-specialty").value =
        state.workspace?.active_tab?.filters?.specialty_prompt || "";
      if (state.testerMode === "review") {
        loadSelectedReviewIntoTester();
      } else {
        refreshTesterOfflineDetection();
      }
      document.getElementById("dialog-jev-tester").showModal();
    };

    document.getElementById("btn-open-jev-tester").addEventListener("click", openJevTesterModal);
    document.getElementById("btn-open-tester-from-act").addEventListener("click", () => {
      document.getElementById("dialog-activation").close();
      openJevTesterModal();
    });

    document.getElementById("btn-tester-mode-custom").addEventListener("click", () => {
      state.testerMode = "custom";
      document.getElementById("btn-tester-mode-custom").classList.add("active");
      document.getElementById("btn-tester-mode-custom").setAttribute("aria-pressed", "true");
      document.getElementById("btn-tester-mode-review").classList.remove("active");
      document.getElementById("btn-tester-mode-review").setAttribute("aria-pressed", "false");
      document.getElementById("tester-review-picker-wrap").hidden = true;
      document.getElementById("textarea-tester-input").readOnly = false;
    });

    document.getElementById("btn-tester-mode-review").addEventListener("click", () => {
      state.testerMode = "review";
      document.getElementById("btn-tester-mode-review").classList.add("active");
      document.getElementById("btn-tester-mode-review").setAttribute("aria-pressed", "true");
      document.getElementById("btn-tester-mode-custom").classList.remove("active");
      document.getElementById("btn-tester-mode-custom").setAttribute("aria-pressed", "false");
      document.getElementById("tester-review-picker-wrap").hidden = false;
      document.getElementById("textarea-tester-input").readOnly = true;
      populateTesterReviewPicker();
      loadSelectedReviewIntoTester();
    });

    document.getElementById("select-tester-review").addEventListener("change", loadSelectedReviewIntoTester);

    document.getElementById("textarea-tester-input").addEventListener("input", () => {
      if (offlineDetectTimer) clearTimeout(offlineDetectTimer);
      offlineDetectTimer = setTimeout(refreshTesterOfflineDetection, 220);
    });

    document.getElementById("btn-tester-run").addEventListener("click", async () => {
      if (!state.workspace?.activation?.unlocked) {
        showToast(t("toast.testerNeedsKey"));
        openActivationModal();
        return;
      }
      const btn = document.getElementById("btn-tester-run");
      btn.disabled = true;
      btn.textContent = t("tester.runBusy");
      try {
        const body = {
          platform: state.platform,
          specialty_prompt: document.getElementById("input-tester-specialty").value.trim(),
          run_live_jev: true,
        };
        if (state.testerMode === "review") {
          body.review_id = Number(document.getElementById("select-tester-review").value);
        } else {
          body.custom_text = document.getElementById("textarea-tester-input").value;
          body.rating = Number(document.getElementById("select-tester-rating").value) || 5;
        }
        const res = await apiCall("POST", "/api/jev/test", body);
        renderTesterResults(res.test_result);
      } catch (err) {
        showToast(`${err}`);
      } finally {
        btn.disabled = false;
        btn.textContent = t("tester.runBtn");
      }
    });

    // Live preview of Interface Size inside Settings modal; revert if cancelled
    document.getElementById("select-ui-scale").addEventListener("change", (e) => {
      applyUiScale(e.target.value, false);
    });
    document.getElementById("dialog-store").addEventListener("close", () => {
      if (state.uiScaleBeforeModal !== null) {
        applyUiScale(state.uiScaleBeforeModal, false);
        state.uiScaleBeforeModal = null;
      }
    });

    // Save Settings modal (Interface Language & Interface Size)
    document.getElementById("btn-save-store").addEventListener("click", () => {
      const nextLang = document.getElementById("select-ui-lang").value;
      if (nextLang && nextLang !== getLang()) {
        setLang(nextLang);
      }
      const nextScale = document.getElementById("select-ui-scale").value;
      state.uiScaleBeforeModal = null;
      applyUiScale(nextScale, true);

      document.getElementById("dialog-store").close();
      showToast(t("toast.settingsSaved"));
    });

    // Inline Edit Store Title & Subtitle modal
    document.getElementById("btn-cancel-edit-store-info").addEventListener("click", () => {
      document.getElementById("dialog-edit-store-info").close();
    });
    document.getElementById("form-edit-store-info").addEventListener("submit", async (e) => {
      e.preventDefault();
      if (!state.workspace) return;
      try {
        const ws = await apiCall("PUT", "/api/store", {
          platform: state.platform,
          tab_id: state.workspace.active_tab.id,
          store_name: document.getElementById("input-edit-store-name").value,
          store_subtitle: document.getElementById("input-edit-store-subtitle").value,
          store_subscript: document.getElementById("input-edit-store-subscript").value,
        });
        applyWorkspacePayload(ws);
        document.getElementById("dialog-edit-store-info").close();
        showToast(t("toast.titleSaved"));
      } catch (err) {
        showToast(`${err}`);
      }
    });

    // Inline Edit QR URL modal
    document.getElementById("btn-cancel-edit-qr").addEventListener("click", () => {
      document.getElementById("dialog-edit-qr").close();
    });
    document.getElementById("form-edit-qr").addEventListener("submit", async (e) => {
      e.preventDefault();
      if (!state.workspace) return;
      try {
        const ws = await apiCall("PUT", "/api/store", {
          platform: state.platform,
          tab_id: state.workspace.active_tab.id,
          review_qr_url: document.getElementById("input-edit-qr-url").value,
          read_reviews_qr_url: document.getElementById("input-edit-read-qr-url").value,
        });
        applyWorkspacePayload(ws);
        document.getElementById("dialog-edit-qr").close();
        showToast(t("toast.qrSaved"));
        const exportQrDlg = document.getElementById("dialog-export-qr");
        if (exportQrDlg && exportQrDlg.open) {
          refreshQrExportModalPreviews();
        }
      } catch (err) {
        showToast(`${err}`);
      }
    });

    // Activation modal
    document.getElementById("btn-unlock-code").addEventListener("click", async () => {
      const code = document.getElementById("input-activation-code").value;
      try {
        const res = await apiCall("POST", "/api/activation/unlock", { code });
        state.workspace.activation = res.activation;
        renderHeaderStatus(state.workspace.profile, res.activation);
        document.getElementById("dialog-activation").close();
        showToast(
          t("toast.aiActivated", { label: formatActivationLabel(res.activation.label) })
        );
      } catch (err) {
        showToast(`${err}`);
      }
    });

    document.getElementById("btn-save-personal-key").addEventListener("click", async () => {
      const pk = document.getElementById("input-personal-orkey").value;
      try {
        const res = await apiCall("POST", "/api/activation/unlock", { personal_key: pk });
        state.workspace.activation = res.activation;
        renderHeaderStatus(state.workspace.profile, res.activation);
        document.getElementById("dialog-activation").close();
        showToast(t("toast.personalKeySaved"));
      } catch (err) {
        showToast(`${err}`);
      }
    });

    document.getElementById("btn-clear-activation").addEventListener("click", async () => {
      const res = await apiCall("POST", "/api/activation/clear", {});
      state.workspace.activation = res.activation;
      renderHeaderStatus(state.workspace.profile, res.activation);
      document.getElementById("dialog-activation").close();
      showToast(t("toast.aiCleared"));
    });

    // Google Takeout import
    document.getElementById("btn-import-gtakeout").addEventListener("click", async () => {
      const fileInput = document.getElementById("file-gtakeout");
      if (!fileInput.files || fileInput.files.length === 0) {
        showToast(t("toast.takeoutMissingFile"));
        return;
      }
      const file = fileInput.files[0];
      const btn = document.getElementById("btn-import-gtakeout");
      btn.disabled = true;
      btn.textContent = t("toast.takeoutImporting");
      try {
        const bytesB64 = await readFileAsBase64(file);
        const ws = await apiCall("POST", "/api/ingest/google-takeout", {
          file_name: file.name,
          bytes_b64: bytesB64,
          store_name: document.getElementById("input-gtakeout-store").value,
          review_qr_url: document.getElementById("input-gtakeout-qr").value,
          read_reviews_qr_url: document.getElementById("input-gtakeout-read-qr").value,
        });
        applyWorkspacePayload(ws);
        document.getElementById("dialog-guide").close();
        showToast(t("toast.takeoutDone", { count: ws.profile.live_review_count }));
      } catch (err) {
        showToast(`${err}`);
      } finally {
        btn.disabled = false;
        btn.textContent = t("guide.gA.submit");
      }
    });

    // Google Business OAuth connect
    document.getElementById("btn-connect-goauth").addEventListener("click", async () => {
      const cid = document.getElementById("input-goauth-cid").value.trim();
      const secret = document.getElementById("input-goauth-secret").value.trim();
      if (!cid || !secret) {
        showToast(t("toast.goauthMissing"));
        return;
      }
      const btn = document.getElementById("btn-connect-goauth");
      btn.disabled = true;
      btn.textContent = t("toast.goauthBusy");
      try {
        const ws = await apiCall("POST", "/api/ingest/google-oauth", {
          client_id: cid,
          client_secret: secret,
        });
        applyWorkspacePayload(ws);
        document.getElementById("dialog-guide").close();
        showToast(t("toast.goauthDone", { count: ws.profile.live_review_count }));
      } catch (err) {
        showToast(`${err}`);
      } finally {
        btn.disabled = false;
        btn.textContent = t("guide.gB.submit");
      }
    });

    // Tripadvisor Content API sync
    document.getElementById("btn-sync-ta-api").addEventListener("click", async () => {
      const apiKey = document.getElementById("input-ta-key").value.trim();
      const loc = document.getElementById("input-ta-loc").value.trim();
      if (!apiKey || !loc) {
        showToast(t("toast.taApiMissing"));
        return;
      }
      const btn = document.getElementById("btn-sync-ta-api");
      btn.disabled = true;
      btn.textContent = t("toast.taApiBusy");
      try {
        const ws = await apiCall("POST", "/api/ingest/tripadvisor-api", {
          api_key: apiKey,
          location_id_or_url: loc,
        });
        applyWorkspacePayload(ws);
        document.getElementById("dialog-guide").close();
        showToast(t("toast.taApiDone", { count: ws.profile.live_review_count }));
      } catch (err) {
        showToast(`${err}`);
      } finally {
        btn.disabled = false;
        btn.textContent = t("guide.taA.submit");
      }
    });

    // Tripadvisor JSON/CSV file import
    document.getElementById("btn-import-ta-file").addEventListener("click", async () => {
      const fileInput = document.getElementById("file-ta-export");
      if (!fileInput.files || fileInput.files.length === 0) {
        showToast(t("toast.taFileMissing"));
        return;
      }
      const file = fileInput.files[0];
      const btn = document.getElementById("btn-import-ta-file");
      btn.disabled = true;
      btn.textContent = t("toast.taFileBusy");
      try {
        const bytesB64 = await readFileAsBase64(file);
        const ws = await apiCall("POST", "/api/ingest/tripadvisor-file", {
          file_name: file.name,
          bytes_b64: bytesB64,
          store_name: document.getElementById("input-tafile-store").value,
          review_qr_url: document.getElementById("input-tafile-qr").value,
          read_reviews_qr_url: document.getElementById("input-tafile-read-qr").value,
        });
        applyWorkspacePayload(ws);
        document.getElementById("dialog-guide").close();
        showToast(t("toast.taFileDone", { count: ws.profile.live_review_count }));
      } catch (err) {
        showToast(`${err}`);
      } finally {
        btn.disabled = false;
        btn.textContent = t("guide.taB.submit");
      }
    });

    // Live UI re-render whenever interface language changes
    onChange(() => {
      if (state.workspace) {
        applyWorkspacePayload(state.workspace);
      }
      if (document.getElementById("dialog-guide").open) {
        syncGuideModalHeader();
      }
      if (document.getElementById("dialog-store").open) {
        syncStoreModalModeOptions();
      }
      if (document.getElementById("dialog-activation").open) {
        syncActivationModalBanner();
      }
      if (document.getElementById("dialog-jev-tester").open) {
        if (state.lastTesterResult) {
          renderTesterResults(state.lastTesterResult);
        } else {
          refreshTesterOfflineDetection();
        }
      }
      if (document.getElementById("dialog-preview-expand").open) {
        updateExpandZoomLabel();
      }
    });
  }

  document.addEventListener("DOMContentLoaded", () => {
    applyUiScale(getSavedUiScale(), false);
    applyDom(document);
    wireEvents();
    initDragAndDrop();
    loadWorkspace(state.platform);
  });
})();
