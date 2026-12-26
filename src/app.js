(function () {
  "use strict";

  const state = {
    platform: localStorage.getItem("mbr_active_platform") === "tripadvisor" ? "tripadvisor" : "google_maps",
    activeTabIdByPlatform: {},
    previewMode: "main_poster", // "main_poster" | "qr_card"
    workspace: null,
    toastTimer: null,
  };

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

  async function loadWorkspace(platformOverride, tabIdOverride) {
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

    try {
      const ws = await apiCall("GET", url);
      applyWorkspacePayload(ws);
    } catch (err) {
      showToast(`Error loading workspace: ${err}`);
    }
  }

  function applyWorkspacePayload(ws) {
    state.workspace = ws;
    if (ws.active_tab && ws.active_tab.id) {
      state.activeTabIdByPlatform[state.platform] = ws.active_tab.id;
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
      statusLabel.textContent = `${profile.store_name} · ${profile.overall_rating.toFixed(1)} (${profile.total_review_count})`;
    } else {
      statusLabel.textContent = `DEMO MODE · ${profile.store_name}`;
    }

    const aiLabel = document.getElementById("ai-status-label");
    aiLabel.textContent = activation.unlocked
      ? `AI Assist · Active (${activation.label || "Jev"})`
      : "AI Assist (Optional)";
  }

  function renderSelectionTabs(tabs, activeTab) {
    const listEl = document.getElementById("selection-tablist");
    listEl.replaceChildren();

    for (const tab of tabs) {
      const isSelected = tab.id === activeTab.id;
      const btn = document.createElement("button");
      btn.type = "button";
      btn.role = "tab";
      btn.className = "selection-tab-btn";
      btn.setAttribute("aria-selected", isSelected ? "true" : "false");

      const nameSpan = document.createElement("span");
      nameSpan.textContent = tab.name;

      const countChip = document.createElement("span");
      countChip.className = "tab-count-chip";
      countChip.textContent = String(tab.selected_review_ids.length);

      btn.append(nameSpan, countChip);
      btn.addEventListener("click", () => {
        if (!isSelected) {
          loadWorkspace(state.platform, tab.id);
        }
      });
      listEl.appendChild(btn);

      if (isSelected) {
        queueMicrotask(() => {
          btn.scrollIntoView({ block: "nearest", inline: "nearest" });
        });
      }
    }

    document.getElementById("btn-delete-tab").disabled = tabs.length <= 1;
  }

  function renderFilterControls(activeTab, languageCounts) {
    const f = activeTab.filters;
    const pillsRow = document.getElementById("lang-pills-row");
    pillsRow.replaceChildren();

    const totalCount = languageCounts.reduce((acc, item) => acc + item.count, 0);
    const allSelected = !f.languages || f.languages.length === 0;

    const allBtn = document.createElement("button");
    allBtn.type = "button";
    allBtn.className = "lang-pill";
    allBtn.setAttribute("aria-pressed", allSelected ? "true" : "false");
    allBtn.textContent = `All / Mixed (${totalCount})`;
    allBtn.addEventListener("click", () => {
      updateActiveTab({ filters: { ...f, languages: [] } });
    });
    pillsRow.appendChild(allBtn);

    for (const lc of languageCounts) {
      const active = (f.languages || []).includes(lc.code);
      const pill = document.createElement("button");
      pill.type = "button";
      pill.className = "lang-pill";
      pill.setAttribute("aria-pressed", active ? "true" : "false");
      pill.textContent = `${lc.name} (${lc.count})`;
      pill.addEventListener("click", () => {
        // Clicking one language sets strict filter to that language (or Shift/multi toggles if already selected with others)
        let nextLangs;
        if (active && f.languages.length === 1) {
          nextLangs = [];
        } else {
          nextLangs = [lc.code];
        }
        updateActiveTab({ filters: { ...f, languages: nextLangs } });
      });
      pillsRow.appendChild(pill);
    }

    document.getElementById("select-min-rating").value = String(Math.floor(f.min_rating || 4));
    document.getElementById("select-date-preset").value = f.date_preset || "all";
    document.getElementById("custom-dates-row").hidden = f.date_preset !== "custom";
    document.getElementById("input-date-from").value = f.date_from || "";
    document.getElementById("input-date-to").value = f.date_to || "";
    const activePreset = f.ranking_preset || "most_recent";
    document.getElementById("select-ranking-preset").value = activePreset;
    document.getElementById("input-specialty-prompt").value = f.specialty_prompt || "";

    // Update scope-aware label on the optional Jev scoring button
    const runBtn = document.getElementById("btn-run-jev");
    if (runBtn && !runBtn.disabled) {
      if (f.languages && f.languages.length === 1) {
        const match = languageCounts.find((lc) => lc.code === f.languages[0]);
        const lbl = match ? `${match.name} (${match.count})` : f.languages[0].toUpperCase();
        runBtn.textContent = `Rank ${lbl} with Jev`;
      } else {
        runBtn.textContent = "Rank All Languages with Jev";
      }
    }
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
    document.getElementById("check-owner-replies").checked = Boolean(l.show_owner_replies);
    document.getElementById("check-google-trans").checked = Boolean(l.use_google_translation);

    const fitPill = document.getElementById("fit-status-pill");
    const fitText = document.getElementById("fit-status-text");
    if (fitReport.fits_on_single_page) {
      fitPill.className = "fit-status-pill ok";
      fitText.textContent = `✓ Fits uncut on 1 page · ${fitReport.columns_used} col · ${fitReport.effective_font_pt.toFixed(1)} pt`;
    } else {
      fitPill.className = "fit-status-pill warn";
      fitText.textContent = fitReport.warning_message || "Page overflow — switch to Auto-Fit or remove 1 review";
    }
  }

  const LANG_OPTIONS = [
    ["en", "EN"],
    ["it", "IT"],
    ["fr", "FR"],
    ["de", "DE"],
    ["es", "ES"],
    ["pt", "PT"],
    ["nl", "NL"],
    ["und", "Short/All"],
  ];

  function formatDisplayDate(iso, fallback) {
    if (iso && iso.length >= 10) {
      const d = new Date(iso);
      if (!Number.isNaN(d.getTime())) {
        return d.toLocaleDateString("en-GB", {
          day: "numeric",
          month: "short",
          year: "numeric",
        });
      }
    }
    return fallback || iso || "";
  }

  function buildReviewListItem(item, isSelectedSection, indexInSelected, totalSelected, selectedIdSet) {
    const rev = item.review || item;
    const isPicked = selectedIdSet.has(rev.id);

    const li = document.createElement("li");
    li.className = `review-item${isPicked ? " is-selected" : ""}`;
    if (rev.detected_lang && rev.detected_lang !== "und") {
      li.lang = rev.detected_lang;
    }

    const topRow = document.createElement("div");
    topRow.className = "rev-top-row";

    const checkLabel = document.createElement("label");
    checkLabel.className = "rev-check-label";
    const checkbox = document.createElement("input");
    checkbox.type = "checkbox";
    checkbox.checked = isPicked;
    checkbox.addEventListener("change", () => {
      toggleReviewSelection(rev.id, checkbox.checked);
    });
    const authorSpan = document.createElement("span");
    authorSpan.textContent = isSelectedSection
      ? `#${indexInSelected + 1} · ${rev.author_name}`
      : rev.author_name;
    checkLabel.append(checkbox, authorSpan);
    topRow.appendChild(checkLabel);

    if (isSelectedSection) {
      const reorderWrap = document.createElement("div");
      reorderWrap.className = "reorder-btns";

      const upBtn = document.createElement("button");
      upBtn.type = "button";
      upBtn.className = "btn btn-xs btn-outline";
      upBtn.textContent = "↑";
      upBtn.disabled = indexInSelected === 0;
      upBtn.setAttribute("aria-label", `Move review by ${rev.author_name} earlier`);
      upBtn.addEventListener("click", () => moveSelectedReview(indexInSelected, -1));

      const downBtn = document.createElement("button");
      downBtn.type = "button";
      downBtn.className = "btn btn-xs btn-outline";
      downBtn.textContent = "↓";
      downBtn.disabled = indexInSelected === totalSelected - 1;
      downBtn.setAttribute("aria-label", `Move review by ${rev.author_name} later`);
      downBtn.addEventListener("click", () => moveSelectedReview(indexInSelected, 1));

      reorderWrap.append(upBtn, downBtn);
      topRow.appendChild(reorderWrap);
    }

    const metaRow = document.createElement("div");
    metaRow.className = "rev-meta-row";

    const ratingChip = document.createElement("span");
    ratingChip.className = "rating-chip";
    const iconChar = state.platform === "tripadvisor" ? "●" : "★";
    ratingChip.textContent = `${rev.rating.toFixed(1)} ${iconChar}`;
    metaRow.appendChild(ratingChip);

    const activePreset = state.workspace?.active_tab?.filters?.ranking_preset || "most_recent";
    const showAiBadges = isAiRankingPreset(activePreset);
    if (showAiBadges && typeof item.lang_rank === "number" && !isSelectedSection) {
      const rankChip = document.createElement("span");
      rankChip.className = "lang-rank-chip";
      rankChip.textContent = `#${item.lang_rank} in ${(rev.detected_lang || "all").toUpperCase()}`;
      metaRow.appendChild(rankChip);
    }

    if (showAiBadges && typeof item.composite_score === "number") {
      const jevChip = document.createElement("span");
      jevChip.className = "jev-score-chip";
      jevChip.textContent = `Jev ${item.composite_score.toFixed(0)}%`;
      if (item.jev) {
        jevChip.title = `Clarity ${(item.jev.clarity_score * 100).toFixed(0)}% · Specificity ${(item.jev.specificity_score * 100).toFixed(0)}% · Warmth ${(item.jev.warmth_score * 100).toFixed(0)}%`;
      }
      metaRow.appendChild(jevChip);
    }

    const dateSpan = document.createElement("span");
    dateSpan.textContent = formatDisplayDate(rev.published_at, rev.raw_time_label);
    metaRow.appendChild(dateSpan);

    // Language tag selector (the ONLY allowed tag adjustment—never edits review text)
    const langSelect = document.createElement("select");
    langSelect.className = "lang-tag-select";
    langSelect.setAttribute("aria-label", `Language tag for review by ${rev.author_name}`);
    let hasOpt = false;
    for (const [code, label] of LANG_OPTIONS) {
      const opt = document.createElement("option");
      opt.value = code;
      opt.textContent = label;
      if (code === rev.detected_lang) {
        opt.selected = true;
        hasOpt = true;
      }
      langSelect.appendChild(opt);
    }
    if (!hasOpt && rev.detected_lang) {
      const opt = document.createElement("option");
      opt.value = rev.detected_lang;
      opt.textContent = rev.detected_lang.toUpperCase();
      opt.selected = true;
      langSelect.appendChild(opt);
    }
    langSelect.addEventListener("change", async () => {
      try {
        const ws = await apiCall("PUT", "/api/reviews/language", {
          platform: state.platform,
          tab_id: state.workspace.active_tab.id,
          review_id: rev.id,
          detected_lang: langSelect.value,
        });
        applyWorkspacePayload(ws);
      } catch (err) {
        showToast(`Failed to update language badge: ${err}`);
      }
    });
    metaRow.appendChild(langSelect);

    const textP = document.createElement("p");
    textP.className = "rev-verbatim-text";
    textP.textContent = rev.original_text || "(Rating without written comment)";

    li.append(topRow, metaRow, textP);

    if (rev.translated_text) {
      const trNote = document.createElement("p");
      trNote.className = "rev-sub-note";
      trNote.textContent = `Translated by Google available: "${rev.translated_text}"`;
      li.appendChild(trNote);
    }
    if (rev.owner_reply_text) {
      const repNote = document.createElement("p");
      repNote.className = "rev-sub-note";
      repNote.textContent = `Owner reply: "${rev.owner_reply_text}"`;
      li.appendChild(repNote);
    }

    return li;
  }

  function renderReviewLists(selectedReviews, rankedReviews, activeTab, profile) {
    document.getElementById("selected-count-badge").textContent = String(selectedReviews.length);
    document.getElementById("candidate-count-badge").textContent = String(rankedReviews.length);
    document.getElementById("source-caption").textContent = profile.source_label;

    const selectedSet = new Set(activeTab.selected_review_ids);
    const selUl = document.getElementById("selected-reviews-list");
    selUl.replaceChildren();

    if (selectedReviews.length === 0) {
      const emptyLi = document.createElement("li");
      emptyLi.className = "helper-caption";
      emptyLi.textContent = "Check reviews below (or click 'Pick Top 4') to add them to this page.";
      selUl.appendChild(emptyLi);
    } else {
      selectedReviews.forEach((item, idx) => {
        selUl.appendChild(
          buildReviewListItem(item, true, idx, selectedReviews.length, selectedSet)
        );
      });
    }

    const candUl = document.getElementById("candidate-reviews-list");
    candUl.replaceChildren();

    const activePreset = activeTab.filters.ranking_preset || "most_recent";
    const isMixedLangs = !activeTab.filters.languages || activeTab.filters.languages.length === 0;
    const shouldGroupByLang = isAiRankingPreset(activePreset) && isMixedLangs;

    if (shouldGroupByLang) {
      // Separate AI-ranked well-written reviews cleanly by language!
      const langNames = new Map(
        (state.workspace.language_counts || []).map((lc) => [lc.code, lc.name])
      );
      const groups = new Map();
      for (const item of rankedReviews) {
        const code = item.detected_lang || "und";
        if (!groups.has(code)) groups.set(code, []);
        groups.get(code).push(item);
      }
      const sortedGroups = [...groups.entries()].sort((a, b) => b[1].length - a[1].length);

      for (const [code, groupItems] of sortedGroups) {
        const hdrLi = document.createElement("li");
        hdrLi.className = "lang-group-header";

        const titleSpan = document.createElement("span");
        titleSpan.textContent = `${langNames.get(code) || code.toUpperCase()} — Best Written (${groupItems.length})`;

        const pickBtn = document.createElement("button");
        pickBtn.type = "button";
        pickBtn.className = "btn btn-xs btn-outline";
        pickBtn.textContent = `Pick Top ${Math.min(3, groupItems.length)}`;
        pickBtn.addEventListener("click", () => {
          const topIds = groupItems.slice(0, 3).map((it) => it.id);
          updateActiveTab({ selected_review_ids: topIds });
        });

        hdrLi.append(titleSpan, pickBtn);
        candUl.appendChild(hdrLi);

        for (const item of groupItems) {
          candUl.appendChild(buildReviewListItem(item, false, 0, 0, selectedSet));
        }
      }
    } else {
      for (const item of rankedReviews) {
        candUl.appendChild(buildReviewListItem(item, false, 0, 0, selectedSet));
      }
    }
  }

  function fitPreviewSvgToStage() {
    const frame = document.getElementById("svg-sheet-frame");
    if (!frame) return;
    const svgEl = frame.querySelector("svg");
    if (!svgEl) return;

    const vb = (svgEl.getAttribute("viewBox") || "").trim().split(/\s+/).map(Number);
    const vbW = vb.length === 4 && vb[2] > 0 ? vb[2] : 595.28;
    const vbH = vb.length === 4 && vb[3] > 0 ? vb[3] : 841.89;

    const rect = frame.getBoundingClientRect();
    const availW = Math.max(rect.width - 4, 120);
    const availH = Math.max(rect.height - 4, 120);
    const scale = Math.min(availW / vbW, availH / vbH);

    svgEl.style.width = `${Math.floor(vbW * scale)}px`;
    svgEl.style.height = `${Math.floor(vbH * scale)}px`;
  }

  function renderPreviewSvg(render) {
    const frame = document.getElementById("svg-sheet-frame");
    const markup =
      state.previewMode === "qr_card" ? render.standalone_qr_svg : render.main_poster_svg;
    frame.innerHTML = markup;
    fitPreviewSvgToStage();
  }

  if (typeof ResizeObserver === "function") {
    window.addEventListener("DOMContentLoaded", () => {
      const stage = document.getElementById("preview-stage-wrapper");
      if (stage) {
        new ResizeObserver(() => fitPreviewSvgToStage()).observe(stage);
      }
    });
  }

  async function updateActiveTab(partial) {
    if (!state.workspace || !state.workspace.active_tab) return;
    const cur = state.workspace.active_tab;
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
      });
      applyWorkspacePayload(ws);
    } catch (err) {
      showToast(`Update failed: ${err}`);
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
    if (!state.workspace) return;
    const ids = [...state.workspace.active_tab.selected_review_ids];
    const target = idx + delta;
    if (target < 0 || target >= ids.length) return;
    const [moved] = ids.splice(idx, 1);
    ids.splice(target, 0, moved);
    updateActiveTab({ selected_review_ids: ids });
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

  function triggerBrowserDownload(bytesB64, mimeType, fileName) {
    const bin = atob(bytesB64);
    const bytes = new Uint8Array(bin.length);
    for (let i = 0; i < bin.length; i++) {
      bytes[i] = bin.charCodeAt(i);
    }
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

  async function exportDocument(target, format) {
    if (!state.workspace) return;
    const fit = state.workspace.render.fit_report;
    if (target === "main_poster" && !fit.fits_on_single_page) {
      const proceed = window.confirm(
        "Warning: The selected reviews currently overflow the bottom of 1 page at this manual font size.\n\nClick Cancel to switch to Auto-Fit or uncheck a review, or OK to export anyway."
      );
      if (!proceed) return;
    }

    try {
      const res = await apiCall("POST", "/api/export", {
        platform: state.platform,
        tab_id: state.workspace.active_tab.id,
        target,
        format,
      });
      triggerBrowserDownload(res.bytes_b64, res.mime_type, res.file_name);
      showToast(`Saved ${res.file_name} to ${res.saved_path}`, true);
    } catch (err) {
      showToast(`Export failed: ${err}`);
    }
  }

  function openGuideModal() {
    const dlg = document.getElementById("dialog-guide");
    const isGoogle = state.platform === "google_maps";
    document.getElementById("guide-platform-eyebrow").textContent = isGoogle
      ? "Google Maps — Store Owner Setup"
      : "Tripadvisor — Store Owner Setup";
    document.getElementById("guide-panel-google").hidden = !isGoogle;
    document.getElementById("guide-panel-tripadvisor").hidden = isGoogle;
    dlg.showModal();
  }

  function openStoreModal() {
    if (!state.workspace) return;
    const p = state.workspace.profile;
    document.getElementById("input-store-name").value = p.store_name;
    document.getElementById("input-store-subtitle").value = p.store_subtitle || "";
    document.getElementById("input-store-qr").value = p.review_qr_url || "";
    document.getElementById("select-poster-locale").value = p.poster_locale || "en";

    const modeSelect = document.getElementById("select-store-mode");
    const liveOpt = modeSelect.querySelector('option[value="live"]');
    liveOpt.disabled = !p.has_live_reviews;
    liveOpt.textContent = p.has_live_reviews
      ? `Verified Live Store Reviews (${p.live_review_count} loaded — No watermark)`
      : "Verified Live Store Reviews (Import real reviews first via '?' button)";
    modeSelect.value = p.mode;

    document.getElementById("dialog-store").showModal();
  }

  function openActivationModal() {
    if (!state.workspace) return;
    const act = state.workspace.activation;
    const banner = document.getElementById("activation-modal-banner");
    const clearBtn = document.getElementById("btn-clear-activation");

    if (act.unlocked) {
      banner.textContent = `✓ AI Ranking is active (${act.label || "Activated"} · Model: ${act.model}).`;
      clearBtn.hidden = false;
    } else {
      banner.textContent =
        act.available_slots_count > 0
          ? `Enter your family Activation Code to unlock TypeSafe Jev (${act.model}) review ranking.`
          : "Enter your Activation Code (or expand below to paste an OpenRouter API key) to enable live Jev AI ranking.";
      clearBtn.hidden = true;
    }
    document.getElementById("input-activation-code").value = "";
    document.getElementById("dialog-activation").showModal();
  }

  function wireEvents() {
    // Platform switcher
    document.getElementById("btn-platform-google").addEventListener("click", () => {
      if (state.platform !== "google_maps") loadWorkspace("google_maps");
    });
    document.getElementById("btn-platform-tripadvisor").addEventListener("click", () => {
      if (state.platform !== "tripadvisor") loadWorkspace("tripadvisor");
    });

    // Header modals
    document.getElementById("btn-open-guide").addEventListener("click", openGuideModal);
    document.getElementById("btn-store-status").addEventListener("click", () => {
      if (state.workspace && state.workspace.profile.mode === "demo") {
        openGuideModal();
      } else {
        openStoreModal();
      }
    });
    document.getElementById("btn-open-store-settings").addEventListener("click", openStoreModal);
    document.getElementById("btn-open-activation").addEventListener("click", openActivationModal);

    // Selection Tabs CRUD
    document.getElementById("btn-new-tab").addEventListener("click", async () => {
      const name = window.prompt("Name for new review selection tab (e.g. 'Italiano', 'English Landscape'):", "New Selection");
      if (!name) return;
      try {
        const ws = await apiCall("POST", "/api/tabs", {
          platform: state.platform,
          name: name.trim(),
        });
        applyWorkspacePayload(ws);
      } catch (err) {
        showToast(`Could not create tab: ${err}`);
      }
    });

    document.getElementById("btn-dup-tab").addEventListener("click", async () => {
      if (!state.workspace) return;
      try {
        const ws = await apiCall("POST", "/api/tabs", {
          platform: state.platform,
          duplicate_from_id: state.workspace.active_tab.id,
        });
        applyWorkspacePayload(ws);
      } catch (err) {
        showToast(`Could not duplicate tab: ${err}`);
      }
    });

    document.getElementById("btn-rename-tab").addEventListener("click", () => {
      if (!state.workspace) return;
      const cur = state.workspace.active_tab;
      const next = window.prompt("Rename selection tab:", cur.name);
      if (next && next.trim()) {
        updateActiveTab({ name: next.trim() });
      }
    });

    document.getElementById("btn-delete-tab").addEventListener("click", async () => {
      if (!state.workspace) return;
      const cur = state.workspace.active_tab;
      if (!window.confirm(`Delete selection tab "${cur.name}"?`)) return;
      try {
        const ws = await apiCall("DELETE", "/api/tabs", { id: cur.id });
        applyWorkspacePayload(ws);
      } catch (err) {
        showToast(`Could not delete tab: ${err}`);
      }
    });

    // Filters
    document.getElementById("select-min-rating").addEventListener("change", (e) => {
      const f = state.workspace.active_tab.filters;
      updateActiveTab({ filters: { ...f, min_rating: Number(e.target.value) } });
    });

    document.getElementById("select-date-preset").addEventListener("change", (e) => {
      const f = state.workspace.active_tab.filters;
      const preset = e.target.value;
      document.getElementById("custom-dates-row").hidden = preset !== "custom";
      updateActiveTab({ filters: { ...f, date_preset: preset } });
    });

    document.getElementById("input-date-from").addEventListener("change", (e) => {
      const f = state.workspace.active_tab.filters;
      updateActiveTab({ filters: { ...f, date_from: e.target.value || null } });
    });

    document.getElementById("input-date-to").addEventListener("change", (e) => {
      const f = state.workspace.active_tab.filters;
      updateActiveTab({ filters: { ...f, date_to: e.target.value || null } });
    });

    document.getElementById("select-ranking-preset").addEventListener("change", (e) => {
      const f = state.workspace.active_tab.filters;
      updateActiveTab({ filters: { ...f, ranking_preset: e.target.value } });
    });

    const runJevScoring = async () => {
      if (!state.workspace) return;
      if (!state.workspace.activation.unlocked) {
        openActivationModal();
        return;
      }
      const btn = document.getElementById("btn-run-jev");
      const specPrompt = document.getElementById("input-specialty-prompt").value.trim();
      btn.disabled = true;
      btn.textContent = "Scoring with Jev...";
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
          const scopeLabel = activeLangs.length > 0 ? activeLangs.join(", ").toUpperCase() : "all languages";
          showToast(
            `Jev scored ${scopeLabel} (${rep.evaluated_count} newly scored, ${rep.cached_skipped_count} cached/skipped).`
          );
        }
      } catch (err) {
        showToast(`${err}`);
      } finally {
        btn.disabled = false;
        btn.textContent = "Rank with Jev AI";
      }
    };

    document.getElementById("btn-run-jev").addEventListener("click", runJevScoring);
    document.getElementById("btn-apply-specialty").addEventListener("click", async () => {
      if (!state.workspace) return;
      const specPrompt = document.getElementById("input-specialty-prompt").value.trim();
      await updateActiveTab({
        filters: { ...state.workspace.active_tab.filters, specialty_prompt: specPrompt },
      });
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
    document.getElementById("btn-view-poster").addEventListener("click", () => {
      state.previewMode = "main_poster";
      document.getElementById("btn-view-poster").classList.add("active");
      document.getElementById("btn-view-poster").setAttribute("aria-pressed", "true");
      document.getElementById("btn-view-qrcard").classList.remove("active");
      document.getElementById("btn-view-qrcard").setAttribute("aria-pressed", "false");
      if (state.workspace) renderPreviewSvg(state.workspace.render);
    });

    document.getElementById("btn-view-qrcard").addEventListener("click", () => {
      state.previewMode = "qr_card";
      document.getElementById("btn-view-qrcard").classList.add("active");
      document.getElementById("btn-view-qrcard").setAttribute("aria-pressed", "true");
      document.getElementById("btn-view-poster").classList.remove("active");
      document.getElementById("btn-view-poster").setAttribute("aria-pressed", "false");
      if (state.workspace) renderPreviewSvg(state.workspace.render);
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
      .getElementById("btn-export-qr-pdf")
      .addEventListener("click", () => exportDocument("qr_card", "pdf"));
    document
      .getElementById("btn-export-qr-svg")
      .addEventListener("click", () => exportDocument("qr_card", "svg"));

    document.getElementById("btn-toast-open-folder").addEventListener("click", async () => {
      try {
        await apiCall("POST", "/api/exports/open-folder", {});
      } catch (err) {
        showToast(`${err}`);
      }
    });

    // Interactive Jev Query Testing Environment
    let testerMode = "custom"; // "custom" | "review"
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
        langOut.textContent = `${tr.detected_lang_name} (${tr.detected_lang.toUpperCase()}) · ${tr.word_count} words`;
        transOut.textContent = tr.translated_text
          ? "Google translation block detected & separated automatically"
          : "Original text only";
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
      document.getElementById("tester-results-container").hidden = true;
      document.getElementById("input-tester-specialty").value =
        state.workspace?.active_tab?.filters?.specialty_prompt || "";
      if (testerMode === "review") {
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
      testerMode = "custom";
      document.getElementById("btn-tester-mode-custom").classList.add("active");
      document.getElementById("btn-tester-mode-custom").setAttribute("aria-pressed", "true");
      document.getElementById("btn-tester-mode-review").classList.remove("active");
      document.getElementById("btn-tester-mode-review").setAttribute("aria-pressed", "false");
      document.getElementById("tester-review-picker-wrap").hidden = true;
      document.getElementById("textarea-tester-input").readOnly = false;
    });

    document.getElementById("btn-tester-mode-review").addEventListener("click", () => {
      testerMode = "review";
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
        showToast("Enter an Activation Code or OpenRouter key in 'AI Assist (Optional)' to run live Jev queries.");
        openActivationModal();
        return;
      }
      const btn = document.getElementById("btn-tester-run");
      btn.disabled = true;
      btn.textContent = "Running All Queries...";
      try {
        const body = {
          platform: state.platform,
          specialty_prompt: document.getElementById("input-tester-specialty").value.trim(),
          run_live_jev: true,
        };
        if (testerMode === "review") {
          body.review_id = Number(document.getElementById("select-tester-review").value);
        } else {
          body.custom_text = document.getElementById("textarea-tester-input").value;
          body.rating = Number(document.getElementById("select-tester-rating").value) || 5;
        }
        const res = await apiCall("POST", "/api/jev/test", body);
        const tr = res.test_result;

        document.getElementById("tester-lang-readout").textContent =
          `${tr.detected_lang_name} (${tr.detected_lang.toUpperCase()}) · ${tr.word_count} words`;

        // Render preset scores summary
        const presetsRow = document.getElementById("tester-presets-row");
        presetsRow.replaceChildren();
        const presets = [
          ["Best Written Overall", tr.preset_scores?.best_overall],
          ["Short & Punchy", tr.preset_scores?.short_punchy],
          ["Detailed Stories", tr.preset_scores?.detailed_stories],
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

        // Render every query card + probability distribution bars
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
          badge.textContent = `${(q.normalized_score * 100).toFixed(1)}% · ${(q.confidence * 100).toFixed(0)}% conf`;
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
      } catch (err) {
        showToast(`${err}`);
      } finally {
        btn.disabled = false;
        btn.textContent = "Run All Jev Queries";
      }
    });

    // Save Store Profile modal
    document.getElementById("btn-save-store").addEventListener("click", async () => {
      try {
        const ws = await apiCall("PUT", "/api/store", {
          platform: state.platform,
          tab_id: state.workspace.active_tab.id,
          store_name: document.getElementById("input-store-name").value,
          store_subtitle: document.getElementById("input-store-subtitle").value,
          review_qr_url: document.getElementById("input-store-qr").value,
          poster_locale: document.getElementById("select-poster-locale").value,
          mode: document.getElementById("select-store-mode").value,
        });
        applyWorkspacePayload(ws);
        document.getElementById("dialog-store").close();
        showToast("Store settings updated.");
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
        showToast(`AI Ranking activated (${res.activation.label}).`);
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
        showToast("Personal OpenRouter key saved and activated.");
      } catch (err) {
        showToast(`${err}`);
      }
    });

    document.getElementById("btn-clear-activation").addEventListener("click", async () => {
      const res = await apiCall("POST", "/api/activation/clear", {});
      state.workspace.activation = res.activation;
      renderHeaderStatus(state.workspace.profile, res.activation);
      document.getElementById("dialog-activation").close();
      showToast("AI key deactivated.");
    });

    // Google Takeout import
    document.getElementById("btn-import-gtakeout").addEventListener("click", async () => {
      const fileInput = document.getElementById("file-gtakeout");
      if (!fileInput.files || fileInput.files.length === 0) {
        showToast("Please choose your Google Takeout .zip or reviews.json file first.");
        return;
      }
      const file = fileInput.files[0];
      const btn = document.getElementById("btn-import-gtakeout");
      btn.disabled = true;
      btn.textContent = "Importing Takeout...";
      try {
        const bytesB64 = await readFileAsBase64(file);
        const ws = await apiCall("POST", "/api/ingest/google-takeout", {
          file_name: file.name,
          bytes_b64: bytesB64,
          store_name: document.getElementById("input-gtakeout-store").value,
          review_qr_url: document.getElementById("input-gtakeout-qr").value,
        });
        applyWorkspacePayload(ws);
        document.getElementById("dialog-guide").close();
        showToast(
          `Imported ${ws.profile.live_review_count} verified Google reviews! Demo watermark removed.`
        );
      } catch (err) {
        showToast(`${err}`);
      } finally {
        btn.disabled = false;
        btn.textContent = "Import Official Google Takeout & Exit Demo Mode";
      }
    });

    // Google Business OAuth connect
    document.getElementById("btn-connect-goauth").addEventListener("click", async () => {
      const cid = document.getElementById("input-goauth-cid").value.trim();
      const secret = document.getElementById("input-goauth-secret").value.trim();
      if (!cid || !secret) {
        showToast("Enter both your Google OAuth Client ID and Client Secret.");
        return;
      }
      const btn = document.getElementById("btn-connect-goauth");
      btn.disabled = true;
      btn.textContent = "Complete sign-in in browser...";
      try {
        const ws = await apiCall("POST", "/api/ingest/google-oauth", {
          client_id: cid,
          client_secret: secret,
        });
        applyWorkspacePayload(ws);
        document.getElementById("dialog-guide").close();
        showToast(`Synced ${ws.profile.live_review_count} Google Business Profile reviews!`);
      } catch (err) {
        showToast(`${err}`);
      } finally {
        btn.disabled = false;
        btn.textContent = "Sign in with Google & Sync All Reviews";
      }
    });

    // Tripadvisor Content API sync
    document.getElementById("btn-sync-ta-api").addEventListener("click", async () => {
      const apiKey = document.getElementById("input-ta-key").value.trim();
      const loc = document.getElementById("input-ta-loc").value.trim();
      if (!apiKey || !loc) {
        showToast("Enter both your Tripadvisor Content API key and store URL/ID.");
        return;
      }
      const btn = document.getElementById("btn-sync-ta-api");
      btn.disabled = true;
      btn.textContent = "Fetching Tripadvisor languages...";
      try {
        const ws = await apiCall("POST", "/api/ingest/tripadvisor-api", {
          api_key: apiKey,
          location_id_or_url: loc,
        });
        applyWorkspacePayload(ws);
        document.getElementById("dialog-guide").close();
        showToast(
          `Synced ${ws.profile.live_review_count} official Tripadvisor reviews! Demo watermark removed.`
        );
      } catch (err) {
        showToast(`${err}`);
      } finally {
        btn.disabled = false;
        btn.textContent = "Fetch Official Tripadvisor Reviews & Exit Demo Mode";
      }
    });

    // Tripadvisor JSON/CSV file import
    document.getElementById("btn-import-ta-file").addEventListener("click", async () => {
      const fileInput = document.getElementById("file-ta-export");
      if (!fileInput.files || fileInput.files.length === 0) {
        showToast("Please select a Tripadvisor JSON or CSV export file.");
        return;
      }
      const file = fileInput.files[0];
      const btn = document.getElementById("btn-import-ta-file");
      btn.disabled = true;
      btn.textContent = "Importing archive...";
      try {
        const bytesB64 = await readFileAsBase64(file);
        const ws = await apiCall("POST", "/api/ingest/tripadvisor-file", {
          file_name: file.name,
          bytes_b64: bytesB64,
          store_name: document.getElementById("input-tafile-store").value,
          review_qr_url: document.getElementById("input-tafile-qr").value,
        });
        applyWorkspacePayload(ws);
        document.getElementById("dialog-guide").close();
        showToast(
          `Imported ${ws.profile.live_review_count} Tripadvisor reviews! Demo watermark removed.`
        );
      } catch (err) {
        showToast(`${err}`);
      } finally {
        btn.disabled = false;
        btn.textContent = "Import Archive & Exit Demo Mode";
      }
    });
  }

  document.addEventListener("DOMContentLoaded", () => {
    wireEvents();
    loadWorkspace(state.platform);
  });
})();
