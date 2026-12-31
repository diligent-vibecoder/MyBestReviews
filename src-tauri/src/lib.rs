pub mod activation;
pub mod database;
pub mod demo_data;
pub mod ingestors;
pub mod jev_ranker;
pub mod language;
pub mod models;
pub mod pdf_export;
pub mod poster_locales;
pub mod poster_svg;

use crate::activation::{ActivationBundle, ActivationManager};
use crate::database::Database;
use crate::ingestors::google::{
    parse_google_takeout_bytes, run_google_oauth_desktop_flow_and_sync,
    sync_google_business_with_token,
};
use crate::ingestors::tripadvisor::{
    parse_tripadvisor_export_bytes, sync_tripadvisor_content_api,
};
use crate::jev_ranker::{
    filter_and_rank_reviews, score_reviews_for_platform, test_review_text_with_jev,
};
use crate::language::language_display_name;
use crate::models::{Platform, Review, ReviewWithScore, SelectionFilters, SelectionLayout};
use crate::pdf_export::convert_svg_to_vector_pdf;
use crate::poster_svg::{render_poster_and_qr_svgs, render_standalone_qr_card_for_mode};
use axum::{
    body::Bytes,
    extract::{Request, State},
    http::{header, Method, StatusCode},
    response::{Html, IntoResponse, Response},
    routing::any,
    Router,
};
use base64::{engine::general_purpose::STANDARD as B64, Engine as _};
use chrono::Utc;
use serde::Serialize;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;

const EMBEDDED_INDEX_HTML: &str = include_str!("../../src/index.html");
const EMBEDDED_STYLES_CSS: &str = include_str!("../../src/styles.css");
const EMBEDDED_I18N_JS: &str = include_str!("../../src/i18n.js");
const EMBEDDED_APP_JS: &str = include_str!("../../src/app.js");

#[derive(Clone)]
pub struct AppState {
    pub data_dir: PathBuf,
    pub db: Database,
    pub activation: ActivationManager,
    pub jev_endpoint_override: Option<String>,
    pub tripadvisor_api_base_override: Option<String>,
    pub google_api_base_override: Option<String>,
}

impl AppState {
    pub fn resolve_default_data_dir(custom: Option<PathBuf>) -> PathBuf {
        if let Some(p) = custom {
            if !p.as_os_str().is_empty() {
                return p;
            }
        }
        dirs::home_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("MyBestReviews")
    }

    pub fn new(custom_data_dir: Option<PathBuf>, seed_demo: bool) -> Result<Self, String> {
        Self::new_with_bundle(custom_data_dir, seed_demo, None)
    }

    pub fn new_with_bundle(
        custom_data_dir: Option<PathBuf>,
        seed_demo: bool,
        bundle_override: Option<ActivationBundle>,
    ) -> Result<Self, String> {
        let data_dir = Self::resolve_default_data_dir(custom_data_dir);
        std::fs::create_dir_all(&data_dir)
            .map_err(|e| format!("Failed to create data directory '{}': {}", data_dir.display(), e))?;
        let db_path = data_dir.join("mybestreviews.db");
        let db = Database::new(&db_path, seed_demo)?;
        let activation = ActivationManager::new_with_bundle(&data_dir, bundle_override);
        Ok(Self {
            data_dir,
            db,
            activation,
            jev_endpoint_override: None,
            tripadvisor_api_base_override: None,
            google_api_base_override: None,
        })
    }

    pub fn exports_dir(&self) -> PathBuf {
        self.data_dir.join("exports")
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct LanguageCountPill {
    pub code: String,
    pub name: String,
    pub count: usize,
}

fn parse_query_params(path_with_query: &str) -> (&str, HashMap<String, String>) {
    let mut map = HashMap::new();
    if let Some((path, qs)) = path_with_query.split_once('?') {
        for pair in qs.split('&') {
            if pair.is_empty() {
                continue;
            }
            if let Some((k, v)) = pair.split_once('=') {
                let dk = urlencoding::decode(k)
                    .map(|s| s.into_owned())
                    .unwrap_or_else(|_| k.to_string());
                let dv = urlencoding::decode(v)
                    .map(|s| s.into_owned())
                    .unwrap_or_else(|_| v.to_string());
                map.insert(dk, dv);
            }
        }
        (path, map)
    } else {
        (path_with_query, map)
    }
}

pub fn build_workspace_payload(
    state: &AppState,
    platform: Platform,
    requested_tab_id: Option<i64>,
) -> Result<Value, String> {
    build_workspace_payload_with_opts(state, platform, requested_tab_id, true)
}

pub fn build_workspace_payload_with_opts(
    state: &AppState,
    platform: Platform,
    requested_tab_id: Option<i64>,
    include_all_reviews: bool,
) -> Result<Value, String> {
    let profile = state.db.get_store_profile(platform)?;
    let mut tabs = state.db.list_selection_tabs(platform)?;
    if tabs.is_empty() {
        let created = state.db.create_selection_tab(
            platform,
            "Main Display",
            SelectionFilters::default(),
            Vec::new(),
            SelectionLayout::default(),
        )?;
        tabs.push(created);
    }

    let active_tab = requested_tab_id
        .and_then(|tid| tabs.iter().find(|t| t.id == tid).cloned())
        .unwrap_or_else(|| tabs[0].clone());

    let all_items = state
        .db
        .list_reviews_with_scores(platform, profile.mode != "live")?;

    // Build language distribution counts across all non-empty reviews in active mode
    let mut lang_tally: HashMap<String, usize> = HashMap::new();
    let mut item_by_id: HashMap<i64, ReviewWithScore> = HashMap::with_capacity(all_items.len());
    for item in &all_items {
        if !item.review.original_text.trim().is_empty() {
            *lang_tally
                .entry(item.review.detected_lang.clone())
                .or_insert(0) += 1;
        }
        item_by_id.insert(item.review.id, item.clone());
    }

    let mut language_counts: Vec<LanguageCountPill> = lang_tally
        .into_iter()
        .map(|(code, count)| LanguageCountPill {
            name: language_display_name(&code).to_string(),
            code,
            count,
        })
        .collect();
    language_counts.sort_by(|a, b| b.count.cmp(&a.count).then_with(|| a.code.cmp(&b.code)));

    let all_reviews_val = if include_all_reviews {
        serde_json::to_value(&all_items).unwrap_or_else(|_| json!([]))
    } else {
        Value::Null
    };

    let all_reviews_summary: Value = if include_all_reviews {
        Value::Array(
            all_items
                .iter()
                .map(|item| {
                    json!({
                        "id": item.review.id,
                        "author_name": item.review.author_name,
                        "rating": item.review.rating,
                        "detected_lang": item.review.detected_lang,
                        "original_text": item.review.original_text,
                    })
                })
                .collect(),
        )
    } else {
        Value::Null
    };

    let ranked_reviews = filter_and_rank_reviews(all_items, &active_tab.filters);

    // Resolve selected reviews in the EXACT manual order stored on `active_tab`
    let mut selected_reviews_with_score: Vec<ReviewWithScore> = Vec::new();
    let mut selected_plain_reviews: Vec<Review> = Vec::new();
    for rid in &active_tab.selected_review_ids {
        if let Some(mut found) = item_by_id.get(rid).cloned() {
            found.composite_score = crate::jev_ranker::compute_composite_score(
                &found.review,
                found.jev.as_ref(),
                &active_tab.filters.ranking_preset,
                &active_tab.filters.specialty_prompt,
            );
            selected_plain_reviews.push(found.review.clone());
            selected_reviews_with_score.push(found);
        }
    }

    let render = render_poster_and_qr_svgs(&profile, &selected_plain_reviews, &active_tab.layout)?;

    let mut resp = json!({
        "profile": profile,
        "activation": state.activation.get_status(),
        "tabs": tabs,
        "active_tab": active_tab,
        "language_counts": language_counts,
        "ranked_reviews": ranked_reviews,
        "selected_reviews": selected_reviews_with_score,
        "render": render,
        "exports_dir": state.exports_dir().to_string_lossy(),
    });
    if include_all_reviews {
        if let Some(obj) = resp.as_object_mut() {
            obj.insert("all_reviews".to_string(), all_reviews_val);
            obj.insert("all_reviews_summary".to_string(), all_reviews_summary);
        }
    }
    Ok(resp)
}

fn sanitize_filename_part(raw: &str) -> String {
    let s: String = raw
        .trim()
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() {
                c.to_ascii_lowercase()
            } else {
                '-'
            }
        })
        .collect();
    let collapsed = s
        .split('-')
        .filter(|seg| !seg.is_empty())
        .collect::<Vec<_>>()
        .join("-");
    if collapsed.is_empty() {
        "poster".to_string()
    } else {
        collapsed.chars().take(42).collect()
    }
}

pub async fn dispatch_api_request(
    state: &AppState,
    method: &str,
    full_path: &str,
    body: Option<Value>,
) -> Result<Value, (u16, String)> {
    let (path, query) = parse_query_params(full_path);
    let m = method.trim().to_uppercase();
    let payload = body.unwrap_or_else(|| json!({}));

    match (m.as_str(), path) {
        ("GET", "/api/workspace") => {
            let p_raw = query
                .get("platform")
                .map(|s| s.as_str())
                .unwrap_or("google_maps");
            let platform = Platform::from_str_lossy(p_raw).map_err(|e| (400, e))?;
            let tab_id = query.get("tab_id").and_then(|s| s.parse::<i64>().ok());
            let skip_all_reviews = query
                .get("skip_all_reviews")
                .map(|s| s == "1" || s.eq_ignore_ascii_case("true"))
                .unwrap_or(false);
            build_workspace_payload_with_opts(state, platform, tab_id, !skip_all_reviews)
                .map_err(|e| (400, e))
        }

        ("PUT", "/api/store") => {
            let p_raw = payload
                .get("platform")
                .and_then(|v| v.as_str())
                .unwrap_or("google_maps");
            let platform = Platform::from_str_lossy(p_raw).map_err(|e| (400, e))?;
            let tab_id = payload.get("tab_id").and_then(|v| v.as_i64());

            state
                .db
                .update_store_display_settings(
                    platform,
                    payload.get("store_name").and_then(|v| v.as_str()),
                    payload.get("store_subtitle").and_then(|v| v.as_str()),
                    payload.get("store_subscript").and_then(|v| v.as_str()),
                    payload.get("review_qr_url").and_then(|v| v.as_str()),
                    payload.get("read_reviews_qr_url").and_then(|v| v.as_str()),
                    payload.get("poster_locale").and_then(|v| v.as_str()),
                    payload.get("mode").and_then(|v| v.as_str()),
                )
                .map_err(|e| (400, e))?;

            build_workspace_payload(state, platform, tab_id).map_err(|e| (400, e))
        }

        ("POST", "/api/tabs") => {
            let p_raw = payload
                .get("platform")
                .and_then(|v| v.as_str())
                .unwrap_or("google_maps");
            let platform = Platform::from_str_lossy(p_raw).map_err(|e| (400, e))?;
            let name = payload
                .get("name")
                .and_then(|v| v.as_str())
                .unwrap_or("New Selection");

            let created = if let Some(dup_id) = payload.get("duplicate_from_id").and_then(|v| v.as_i64()) {
                let src = state.db.get_selection_tab(dup_id).map_err(|e| (404, e))?;
                let copy_name = if payload.get("name").and_then(|v| v.as_str()).is_some() {
                    name.to_string()
                } else {
                    format!("{} (Copy)", src.name)
                };
                state
                    .db
                    .create_selection_tab(
                        platform,
                        &copy_name,
                        src.filters,
                        src.selected_review_ids,
                        src.layout,
                    )
                    .map_err(|e| (400, e))?
            } else {
                // Default new tab picks top 3 reviews matching default filter
                let items = state.db.list_reviews_for_active_mode(platform).map_err(|e| (400, e))?;
                let default_filters = SelectionFilters::default();
                let ranked = filter_and_rank_reviews(items, &default_filters);
                let initial_ids: Vec<i64> = ranked.iter().take(3).map(|r| r.review.id).collect();
                state
                    .db
                    .create_selection_tab(
                        platform,
                        name,
                        default_filters,
                        initial_ids,
                        SelectionLayout::default(),
                    )
                    .map_err(|e| (400, e))?
            };

            build_workspace_payload(state, platform, Some(created.id)).map_err(|e| (400, e))
        }

        ("PUT", "/api/tabs") => {
            let tab_id = payload
                .get("id")
                .and_then(|v| v.as_i64())
                .ok_or_else(|| (400, "Missing selection tab 'id'.".to_string()))?;
            let persist_only = payload
                .get("persist_only")
                .and_then(|v| v.as_bool())
                .unwrap_or(false);
            let skip_all_reviews = payload
                .get("skip_all_reviews")
                .and_then(|v| v.as_bool())
                .unwrap_or(false);
            let mut existing = state.db.get_selection_tab(tab_id).map_err(|e| (404, e))?;

            if let Some(n) = payload.get("name").and_then(|v| v.as_str()) {
                existing.name = n.to_string();
            }
            if let Some(f_val) = payload.get("filters") {
                existing.filters = serde_json::from_value(f_val.clone())
                    .map_err(|e| (400, format!("Invalid filters payload: {}", e)))?;
            }
            if let Some(ids_val) = payload.get("selected_review_ids") {
                existing.selected_review_ids = serde_json::from_value(ids_val.clone())
                    .map_err(|e| (400, format!("Invalid selected_review_ids: {}", e)))?;
            }
            if let Some(l_val) = payload.get("layout") {
                existing.layout = serde_json::from_value(l_val.clone())
                    .map_err(|e| (400, format!("Invalid layout payload: {}", e)))?;
            }

            let updated = state.db.update_selection_tab(&existing).map_err(|e| (400, e))?;
            if persist_only {
                return Ok(json!({
                    "ok": true,
                    "active_tab": updated,
                }));
            }
            let platform = Platform::from_str_lossy(&updated.platform).map_err(|e| (400, e))?;
            build_workspace_payload_with_opts(
                state,
                platform,
                Some(updated.id),
                !skip_all_reviews,
            )
            .map_err(|e| (400, e))
        }

        ("DELETE", "/api/tabs") => {
            let tab_id = payload
                .get("id")
                .and_then(|v| v.as_i64())
                .or_else(|| query.get("id").and_then(|s| s.parse::<i64>().ok()))
                .ok_or_else(|| (400, "Missing selection tab 'id'.".to_string()))?;
            let existing = state.db.get_selection_tab(tab_id).map_err(|e| (404, e))?;
            let platform = Platform::from_str_lossy(&existing.platform).map_err(|e| (400, e))?;
            state.db.delete_selection_tab(tab_id).map_err(|e| (400, e))?;
            build_workspace_payload(state, platform, None).map_err(|e| (400, e))
        }

        ("PUT", "/api/reviews/language") => {
            let review_id = payload
                .get("review_id")
                .and_then(|v| v.as_i64())
                .ok_or_else(|| (400, "Missing 'review_id'.".to_string()))?;
            let lang = payload
                .get("detected_lang")
                .and_then(|v| v.as_str())
                .ok_or_else(|| (400, "Missing 'detected_lang'.".to_string()))?;
            let p_raw = payload
                .get("platform")
                .and_then(|v| v.as_str())
                .unwrap_or("google_maps");
            let platform = Platform::from_str_lossy(p_raw).map_err(|e| (400, e))?;
            let tab_id = payload.get("tab_id").and_then(|v| v.as_i64());
            let persist_only = payload
                .get("persist_only")
                .and_then(|v| v.as_bool())
                .unwrap_or(false);

            state
                .db
                .update_review_language(review_id, lang)
                .map_err(|e| (400, e))?;
            if persist_only {
                let clean = lang.trim().to_lowercase();
                return Ok(json!({
                    "ok": true,
                    "review_id": review_id,
                    "detected_lang": clean,
                }));
            }
            build_workspace_payload(state, platform, tab_id).map_err(|e| (400, e))
        }

        ("POST", "/api/activation/unlock") => {
            let status = if let Some(pk) = payload
                .get("personal_key")
                .and_then(|v| v.as_str())
                .map(|s| s.trim())
                .filter(|s| !s.is_empty())
            {
                let model = payload.get("model").and_then(|v| v.as_str());
                state
                    .activation
                    .activate_with_personal_key(pk, model)
                    .map_err(|e| (400, e))?
            } else {
                let code = payload
                    .get("code")
                    .and_then(|v| v.as_str())
                    .unwrap_or("");
                state
                    .activation
                    .activate_with_code(code)
                    .map_err(|e| (400, e))?
            };
            Ok(json!({ "activation": status }))
        }

        ("POST", "/api/activation/clear") => {
            let status = state.activation.clear_activation();
            Ok(json!({ "activation": status }))
        }

        ("POST", "/api/jev/score") => {
            let p_raw = payload
                .get("platform")
                .and_then(|v| v.as_str())
                .unwrap_or("google_maps");
            let platform = Platform::from_str_lossy(p_raw).map_err(|e| (400, e))?;
            let tab_id = payload.get("tab_id").and_then(|v| v.as_i64());
            let specialty_prompt = payload
                .get("specialty_prompt")
                .and_then(|v| v.as_str())
                .unwrap_or("");
            let force_rescore = payload
                .get("force_rescore")
                .and_then(|v| v.as_bool())
                .unwrap_or(false);
            let languages_filter: Option<Vec<String>> = payload
                .get("languages")
                .and_then(|v| serde_json::from_value(v.clone()).ok());

            let api_key = state.activation.get_api_key().ok_or_else(|| {
                (
                    401,
                    "AI Assist is optional and currently locked. Enter your family Activation Code (or personal OpenRouter API key) first."
                        .to_string(),
                )
            })?;
            let model = state.activation.get_model();

            let report = score_reviews_for_platform(
                &state.db,
                platform,
                &api_key,
                &model,
                specialty_prompt,
                languages_filter.as_deref(),
                state.jev_endpoint_override.as_deref(),
                force_rescore,
            )
            .await
            .map_err(|e| (400, e))?;

            let mut ws = build_workspace_payload(state, platform, tab_id).map_err(|e| (400, e))?;
            if let Some(obj) = ws.as_object_mut() {
                obj.insert("score_report".to_string(), json!(report));
            }
            Ok(ws)
        }

        ("POST", "/api/jev/test") => {
            let p_raw = payload
                .get("platform")
                .and_then(|v| v.as_str())
                .unwrap_or("google_maps");
            let platform = Platform::from_str_lossy(p_raw).map_err(|e| (400, e))?;
            let specialty_prompt = payload
                .get("specialty_prompt")
                .and_then(|v| v.as_str())
                .unwrap_or("");
            let run_live_jev = payload
                .get("run_live_jev")
                .and_then(|v| v.as_bool())
                .unwrap_or(true);

            let (raw_text, rating, author_name, explicit_lang) =
                if let Some(rid) = payload.get("review_id").and_then(|v| v.as_i64()) {
                    let all_items = state
                        .db
                        .list_reviews_for_active_mode(platform)
                        .map_err(|e| (400, e))?;
                    let found = all_items
                        .into_iter()
                        .find(|item| item.review.id == rid)
                        .ok_or_else(|| (404, format!("Review #{} not found.", rid)))?;
                    (
                        found.review.original_text,
                        found.review.rating,
                        found.review.author_name,
                        Some(found.review.detected_lang),
                    )
                } else {
                    let custom = payload
                        .get("custom_text")
                        .and_then(|v| v.as_str())
                        .unwrap_or("")
                        .to_string();
                    let r = payload
                        .get("rating")
                        .and_then(|v| v.as_f64())
                        .unwrap_or(5.0);
                    (custom, r, "Arbitrary Test Text".to_string(), None)
                };

            let api_key = state.activation.get_api_key();
            let model = state.activation.get_model();

            let result = test_review_text_with_jev(
                &raw_text,
                platform,
                rating,
                &author_name,
                explicit_lang.as_deref(),
                specialty_prompt,
                run_live_jev,
                api_key.as_deref(),
                &model,
                state.jev_endpoint_override.as_deref(),
            )
            .await
            .map_err(|e| (if e.contains("Activation Code") { 401 } else { 400 }, e))?;

            Ok(json!({ "test_result": result }))
        }

        ("POST", "/api/ingest/google-takeout") => {
            let file_name = payload
                .get("file_name")
                .and_then(|v| v.as_str())
                .unwrap_or("reviews.json");
            let b64_str = payload
                .get("bytes_b64")
                .and_then(|v| v.as_str())
                .ok_or_else(|| (400, "Missing 'bytes_b64' file payload.".to_string()))?;
            let raw_bytes = B64
                .decode(b64_str.trim())
                .map_err(|_| (400, "Invalid base64 file encoding.".to_string()))?;

            let parsed = parse_google_takeout_bytes(&raw_bytes, file_name).map_err(|e| (400, e))?;

            let name_override = payload
                .get("store_name")
                .and_then(|v| v.as_str())
                .map(|s| s.trim())
                .filter(|s| !s.is_empty());
            let qr_override = payload
                .get("review_qr_url")
                .and_then(|v| v.as_str())
                .map(|s| s.trim())
                .filter(|s| !s.is_empty());
            let read_qr_override = payload
                .get("read_reviews_qr_url")
                .and_then(|v| v.as_str())
                .map(|s| s.trim())
                .filter(|s| !s.is_empty());

            let final_name = name_override
                .or(parsed.store_name.as_deref())
                .unwrap_or("My Google Maps Store");
            let final_qr = qr_override.or(parsed.review_qr_url.as_deref());
            let final_read_qr = read_qr_override.or(parsed.read_reviews_qr_url.as_deref());
            let now = Utc::now().to_rfc3339();

            state
                .db
                .set_live_store_snapshot(
                    Platform::GoogleMaps,
                    final_name,
                    parsed.store_subtitle.as_deref(),
                    parsed.overall_rating,
                    parsed.total_review_count,
                    final_qr,
                    final_read_qr,
                    &parsed.source_label,
                    &now,
                    &parsed.reviews,
                    true,
                )
                .map_err(|e| (400, e))?;

            build_workspace_payload(state, Platform::GoogleMaps, None).map_err(|e| (400, e))
        }

        ("POST", "/api/ingest/google-oauth") => {
            let loc_override = payload
                .get("location_resource")
                .and_then(|v| v.as_str())
                .map(|s| s.trim())
                .filter(|s| !s.is_empty());

            let parsed = if let Some(tok) = payload
                .get("access_token")
                .and_then(|v| v.as_str())
                .map(|s| s.trim())
                .filter(|s| !s.is_empty())
            {
                sync_google_business_with_token(
                    tok,
                    loc_override,
                    state.google_api_base_override.as_deref(),
                    state.google_api_base_override.as_deref(),
                )
                .await
                .map_err(|e| (400, e))?
            } else {
                let cid = payload
                    .get("client_id")
                    .and_then(|v| v.as_str())
                    .unwrap_or("");
                let csec = payload
                    .get("client_secret")
                    .and_then(|v| v.as_str())
                    .unwrap_or("");
                let (imp, creds) = run_google_oauth_desktop_flow_and_sync(cid, csec, loc_override)
                    .await
                    .map_err(|e| (400, e))?;
                let _ = state.db.save_store_credentials(Platform::GoogleMaps, &creds);
                imp
            };

            let qr_override = payload
                .get("review_qr_url")
                .and_then(|v| v.as_str())
                .map(|s| s.trim())
                .filter(|s| !s.is_empty());
            let read_qr_override = payload
                .get("read_reviews_qr_url")
                .and_then(|v| v.as_str())
                .map(|s| s.trim())
                .filter(|s| !s.is_empty());
            let now = Utc::now().to_rfc3339();

            state
                .db
                .set_live_store_snapshot(
                    Platform::GoogleMaps,
                    parsed.store_name.as_deref().unwrap_or("Verified Google Store"),
                    parsed.store_subtitle.as_deref(),
                    parsed.overall_rating,
                    parsed.total_review_count,
                    qr_override.or(parsed.review_qr_url.as_deref()),
                    read_qr_override.or(parsed.read_reviews_qr_url.as_deref()),
                    &parsed.source_label,
                    &now,
                    &parsed.reviews,
                    true,
                )
                .map_err(|e| (400, e))?;

            build_workspace_payload(state, Platform::GoogleMaps, None).map_err(|e| (400, e))
        }

        ("POST", "/api/ingest/tripadvisor-api") => {
            let api_key = payload
                .get("api_key")
                .and_then(|v| v.as_str())
                .unwrap_or("");
            let loc = payload
                .get("location_id_or_url")
                .and_then(|v| v.as_str())
                .unwrap_or("");
            let langs: Option<Vec<String>> = payload
                .get("languages")
                .and_then(|v| serde_json::from_value(v.clone()).ok());

            let parsed = sync_tripadvisor_content_api(
                api_key,
                loc,
                langs.as_deref(),
                state.tripadvisor_api_base_override.as_deref(),
            )
            .await
            .map_err(|e| (400, e))?;

            let _ = state.db.save_store_credentials(
                Platform::Tripadvisor,
                &json!({
                    "auth_method": "tripadvisor_content_api",
                    "location_id_or_url": loc,
                }),
            );

            let qr_override = payload
                .get("review_qr_url")
                .and_then(|v| v.as_str())
                .map(|s| s.trim())
                .filter(|s| !s.is_empty());
            let read_qr_override = payload
                .get("read_reviews_qr_url")
                .and_then(|v| v.as_str())
                .map(|s| s.trim())
                .filter(|s| !s.is_empty());
            let now = Utc::now().to_rfc3339();

            state
                .db
                .set_live_store_snapshot(
                    Platform::Tripadvisor,
                    parsed.store_name.as_deref().unwrap_or("Verified Tripadvisor Store"),
                    parsed.store_subtitle.as_deref(),
                    parsed.overall_rating,
                    parsed.total_review_count,
                    qr_override.or(parsed.review_qr_url.as_deref()),
                    read_qr_override.or(parsed.read_reviews_qr_url.as_deref()),
                    &parsed.source_label,
                    &now,
                    &parsed.reviews,
                    true,
                )
                .map_err(|e| (400, e))?;

            build_workspace_payload(state, Platform::Tripadvisor, None).map_err(|e| (400, e))
        }

        ("POST", "/api/ingest/tripadvisor-file") => {
            let file_name = payload
                .get("file_name")
                .and_then(|v| v.as_str())
                .unwrap_or("tripadvisor_reviews.csv");
            let b64_str = payload
                .get("bytes_b64")
                .and_then(|v| v.as_str())
                .ok_or_else(|| (400, "Missing 'bytes_b64' file payload.".to_string()))?;
            let raw_bytes = B64
                .decode(b64_str.trim())
                .map_err(|_| (400, "Invalid base64 file encoding.".to_string()))?;

            let parsed =
                parse_tripadvisor_export_bytes(&raw_bytes, file_name).map_err(|e| (400, e))?;

            let name_override = payload
                .get("store_name")
                .and_then(|v| v.as_str())
                .map(|s| s.trim())
                .filter(|s| !s.is_empty());
            let qr_override = payload
                .get("review_qr_url")
                .and_then(|v| v.as_str())
                .map(|s| s.trim())
                .filter(|s| !s.is_empty());
            let read_qr_override = payload
                .get("read_reviews_qr_url")
                .and_then(|v| v.as_str())
                .map(|s| s.trim())
                .filter(|s| !s.is_empty());

            let final_name = name_override
                .or(parsed.store_name.as_deref())
                .unwrap_or("My Tripadvisor Business");
            let now = Utc::now().to_rfc3339();

            state
                .db
                .set_live_store_snapshot(
                    Platform::Tripadvisor,
                    final_name,
                    parsed.store_subtitle.as_deref(),
                    parsed.overall_rating,
                    parsed.total_review_count,
                    qr_override.or(parsed.review_qr_url.as_deref()),
                    read_qr_override.or(parsed.read_reviews_qr_url.as_deref()),
                    &parsed.source_label,
                    &now,
                    &parsed.reviews,
                    true,
                )
                .map_err(|e| (400, e))?;

            build_workspace_payload(state, Platform::Tripadvisor, None).map_err(|e| (400, e))
        }

        ("GET", "/api/qr-card/previews") => {
            let p_raw = query
                .get("platform")
                .map(|s| s.as_str())
                .unwrap_or("google_maps");
            let platform = Platform::from_str_lossy(p_raw).map_err(|e| (400, e))?;
            let shape = match query
                .get("shape")
                .map(|s| s.trim().to_lowercase())
                .as_deref()
            {
                Some("landscape") => "landscape",
                Some("square") => "square",
                _ => "portrait",
            };
            let profile = state.db.get_store_profile(platform).map_err(|e| (400, e))?;
            let (read_svg, _) =
                render_standalone_qr_card_for_mode(&profile, "read", shape).map_err(|e| (400, e))?;
            let (leave_svg, _) =
                render_standalone_qr_card_for_mode(&profile, "leave", shape).map_err(|e| (400, e))?;
            let (both_svg, _) =
                render_standalone_qr_card_for_mode(&profile, "both", shape).map_err(|e| (400, e))?;
            Ok(json!({
                "shape": shape,
                "read_svg": read_svg,
                "leave_svg": leave_svg,
                "both_svg": both_svg,
            }))
        }

        ("POST", "/api/export") => {
            let p_raw = payload
                .get("platform")
                .and_then(|v| v.as_str())
                .unwrap_or("google_maps");
            let platform = Platform::from_str_lossy(p_raw).map_err(|e| (400, e))?;
            let tab_id = payload
                .get("tab_id")
                .and_then(|v| v.as_i64())
                .ok_or_else(|| (400, "Missing 'tab_id'.".to_string()))?;
            let target = payload
                .get("target")
                .and_then(|v| v.as_str())
                .unwrap_or("main_poster"); // "main_poster" | "qr_card"
            let format = payload
                .get("format")
                .and_then(|v| v.as_str())
                .unwrap_or("pdf")
                .to_lowercase();
            let qr_mode_opt = payload
                .get("qr_mode")
                .and_then(|v| v.as_str())
                .map(|s| s.trim().to_lowercase())
                .filter(|s| matches!(s.as_str(), "read" | "leave" | "both"));
            let qr_shape_opt = payload
                .get("qr_shape")
                .and_then(|v| v.as_str())
                .map(|s| s.trim().to_lowercase())
                .filter(|s| matches!(s.as_str(), "portrait" | "landscape" | "square"));

            let profile = state.db.get_store_profile(platform).map_err(|e| (400, e))?;
            let tab = state.db.get_selection_tab(tab_id).map_err(|e| (404, e))?;
            let all_items = state
                .db
                .list_reviews_for_active_mode(platform)
                .map_err(|e| (400, e))?;
            let by_id: HashMap<i64, Review> = all_items
                .into_iter()
                .map(|rw| (rw.review.id, rw.review))
                .collect();

            let selected: Vec<Review> = tab
                .selected_review_ids
                .iter()
                .filter_map(|id| by_id.get(id).cloned())
                .collect();

            let rendered = render_poster_and_qr_svgs(&profile, &selected, &tab.layout)
                .map_err(|e| (400, e))?;

            let custom_qr_svg = if target == "qr_card" && (qr_mode_opt.is_some() || qr_shape_opt.is_some()) {
                let mode = qr_mode_opt.as_deref().unwrap_or("leave");
                let shape = qr_shape_opt.as_deref().unwrap_or("portrait");
                Some(
                    render_standalone_qr_card_for_mode(&profile, mode, shape)
                        .map_err(|e| (400, e))?
                        .0,
                )
            } else {
                None
            };

            let svg_str = if target == "qr_card" {
                custom_qr_svg.as_deref().unwrap_or(&rendered.standalone_qr_svg)
            } else {
                &rendered.main_poster_svg
            };

            let (ext, mime, out_bytes) = if format == "svg" {
                ("svg", "image/svg+xml", svg_str.as_bytes().to_vec())
            } else {
                let pdf_bytes = convert_svg_to_vector_pdf(svg_str).map_err(|e| (500, e))?;
                ("pdf", "application/pdf", pdf_bytes)
            };

            let prompt_save_dialog = payload
                .get("prompt_save_dialog")
                .and_then(|v| v.as_bool())
                .unwrap_or(false);
            let save_to_disk = payload
                .get("save_to_disk")
                .and_then(|v| v.as_bool())
                .unwrap_or(true);

            let date_tag = Utc::now().format("%Y%m%d-%H%M%S");
            let file_stem = if target == "qr_card" {
                if qr_mode_opt.is_some() || qr_shape_opt.is_some() {
                    format!(
                        "{}-{}-qr-card-{}-{}-{}",
                        platform.as_str(),
                        sanitize_filename_part(&profile.store_name),
                        qr_mode_opt.as_deref().unwrap_or("leave"),
                        qr_shape_opt.as_deref().unwrap_or("portrait"),
                        date_tag
                    )
                } else {
                    format!(
                        "{}-{}-qr-card-{}",
                        platform.as_str(),
                        sanitize_filename_part(&profile.store_name),
                        date_tag
                    )
                }
            } else {
                format!(
                    "{}-{}-{}-{}",
                    platform.as_str(),
                    sanitize_filename_part(&profile.store_name),
                    sanitize_filename_part(&tab.name),
                    date_tag
                )
            };
            let file_name = format!("{}.{}", file_stem, ext);

            if prompt_save_dialog {
                let mut dialog = rfd::AsyncFileDialog::new()
                    .set_file_name(&file_name)
                    .add_filter(
                        if ext == "svg" {
                            "SVG Vector Image"
                        } else {
                            "PDF Document"
                        },
                        &[ext],
                    );
                if let Some(default_dir) = dirs::desktop_dir()
                    .or_else(dirs::document_dir)
                    .or_else(dirs::home_dir)
                {
                    dialog = dialog.set_directory(default_dir);
                }

                let Some(handle) = dialog.save_file().await else {
                    return Ok(json!({ "cancelled": true }));
                };

                let mut out_path = handle.path().to_path_buf();
                let has_matching_ext = out_path
                    .extension()
                    .and_then(|s| s.to_str())
                    .map(|s| s.eq_ignore_ascii_case(ext))
                    .unwrap_or(false);
                if !has_matching_ext {
                    let mut os_str = out_path.into_os_string();
                    os_str.push(".");
                    os_str.push(ext);
                    out_path = PathBuf::from(os_str);
                }

                std::fs::write(&out_path, &out_bytes)
                    .map_err(|e| (500, format!("Failed writing export file: {}", e)))?;

                let chosen_name = out_path
                    .file_name()
                    .and_then(|s| s.to_str())
                    .unwrap_or(&file_name)
                    .to_string();
                let saved_dir = out_path
                    .parent()
                    .map(|p| p.to_string_lossy().to_string())
                    .unwrap_or_default();

                return Ok(json!({
                    "cancelled": false,
                    "file_name": chosen_name,
                    "saved_path": out_path.to_string_lossy(),
                    "saved_dir": saved_dir,
                    "exports_dir": saved_dir,
                    "mime_type": mime,
                    "fit_report": rendered.fit_report,
                }));
            }

            if !save_to_disk {
                return Ok(json!({
                    "cancelled": false,
                    "file_name": file_name,
                    "mime_type": mime,
                    "bytes_b64": B64.encode(&out_bytes),
                    "fit_report": rendered.fit_report,
                }));
            }

            let exports_dir = state.exports_dir();
            std::fs::create_dir_all(&exports_dir)
                .map_err(|e| (500, format!("Failed to create exports directory: {}", e)))?;

            let out_path = exports_dir.join(&file_name);
            std::fs::write(&out_path, &out_bytes)
                .map_err(|e| (500, format!("Failed writing export file: {}", e)))?;

            Ok(json!({
                "cancelled": false,
                "file_name": file_name,
                "saved_path": out_path.to_string_lossy(),
                "saved_dir": exports_dir.to_string_lossy(),
                "exports_dir": exports_dir.to_string_lossy(),
                "mime_type": mime,
                "bytes_b64": B64.encode(&out_bytes),
                "fit_report": rendered.fit_report,
            }))
        }

        ("POST", "/api/exports/open-folder") => {
            let requested_dir = payload
                .get("folder_path")
                .and_then(|v| v.as_str())
                .map(|s| s.trim())
                .filter(|s| !s.is_empty())
                .map(PathBuf::from)
                .filter(|p| p.is_dir());
            let dir = match requested_dir {
                Some(d) => d,
                None => {
                    let fallback = state.exports_dir();
                    let _ = std::fs::create_dir_all(&fallback);
                    fallback
                }
            };
            open::that(&dir)
                .map_err(|e| (500, format!("Could not open folder '{}': {}", dir.display(), e)))?;
            Ok(json!({ "opened": dir.to_string_lossy() }))
        }

        _ => Err((404, format!("Unknown API endpoint: {} {}", m, path))),
    }
}

#[derive(Clone)]
struct HttpShared {
    app_state: AppState,
}

pub fn build_axum_router(app_state: AppState) -> Router {
    let shared = Arc::new(HttpShared { app_state });
    Router::new()
        .route("/", any(handle_index))
        .route("/styles.css", any(handle_static))
        .route("/i18n.js", any(handle_static))
        .route("/app.js", any(handle_static))
        .route("/api/{*rest}", any(handle_api))
        .with_state(shared)
}

async fn handle_index() -> impl IntoResponse {
    Html(EMBEDDED_INDEX_HTML)
}

async fn handle_static(req: Request) -> Response {
    let path = req.uri().path();
    if path.ends_with("styles.css") {
        (
            StatusCode::OK,
            [(header::CONTENT_TYPE, "text/css; charset=utf-8")],
            EMBEDDED_STYLES_CSS,
        )
            .into_response()
    } else if path.ends_with("i18n.js") {
        (
            StatusCode::OK,
            [(
                header::CONTENT_TYPE,
                "application/javascript; charset=utf-8",
            )],
            EMBEDDED_I18N_JS,
        )
            .into_response()
    } else if path.ends_with("app.js") {
        (
            StatusCode::OK,
            [(
                header::CONTENT_TYPE,
                "application/javascript; charset=utf-8",
            )],
            EMBEDDED_APP_JS,
        )
            .into_response()
    } else {
        (StatusCode::NOT_FOUND, "Not found").into_response()
    }
}

async fn handle_api(
    State(st): State<Arc<HttpShared>>,
    method: Method,
    req: Request,
) -> Response {
    let uri = req.uri().clone();
    let full_path = match uri.query() {
        Some(q) => format!("{}?{}", uri.path(), q),
        None => uri.path().to_string(),
    };
    let body_bytes: Bytes = axum::body::to_bytes(req.into_body(), 32 * 1024 * 1024)
        .await
        .unwrap_or_default();
    let body_val: Option<Value> = if body_bytes.is_empty() {
        None
    } else {
        serde_json::from_slice(&body_bytes).ok()
    };

    match dispatch_api_request(&st.app_state, method.as_str(), &full_path, body_val).await {
        Ok(val) => (
            StatusCode::OK,
            [(header::CONTENT_TYPE, "application/json")],
            serde_json::to_string(&val).unwrap_or_else(|_| "{}".to_string()),
        )
            .into_response(),
        Err((code, detail)) => {
            let status = StatusCode::from_u16(code).unwrap_or(StatusCode::BAD_REQUEST);
            (
                status,
                [(header::CONTENT_TYPE, "application/json")],
                serde_json::to_string(&json!({ "detail": detail }))
                    .unwrap_or_else(|_| "{}".to_string()),
            )
                .into_response()
        }
    }
}

#[cfg(all(feature = "desktop", not(test)))]
#[tauri::command]
async fn api_dispatch(
    state: tauri::State<'_, AppState>,
    method: String,
    path: String,
    body: Option<Value>,
) -> Result<Value, String> {
    match dispatch_api_request(&state, &method, &path, body).await {
        Ok(val) => Ok(val),
        Err((_code, detail)) => Err(detail),
    }
}

#[cfg(all(feature = "desktop", not(test)))]
pub fn run_tauri_app(custom_data_dir: Option<PathBuf>) {
    let app_state = AppState::new(custom_data_dir, true).expect("Failed to initialize MyBestReviews AppState");

    tauri::Builder::default()
        .manage(app_state.clone())
        .invoke_handler(tauri::generate_handler![api_dispatch])
        .setup(move |_app| {
            let http_state = app_state.clone();
            tauri::async_runtime::spawn(async move {
                let router = build_axum_router(http_state);
                if let Ok(listener) = tokio::net::TcpListener::bind("127.0.0.1:8788").await {
                    let _ = axum::serve(listener, router).await;
                }
            });
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running MyBestReviews tauri application");
}

pub async fn run_standalone_http_server(
    custom_data_dir: Option<PathBuf>,
    port: u16,
) -> Result<(), String> {
    let app_state = AppState::new(custom_data_dir, true)?;
    let router = build_axum_router(app_state);
    let addr = format!("127.0.0.1:{}", port);
    let listener = tokio::net::TcpListener::bind(&addr)
        .await
        .map_err(|e| format!("Failed to bind {}: {}", addr, e))?;
    println!("MyBestReviews local server running on http://{}", addr);
    axum::serve(listener, router)
        .await
        .map_err(|e| format!("Server error: {}", e))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::activation::{create_activation_bundle, unlock_bundle_with_code};
    use crate::ingestors::tripadvisor::extract_tripadvisor_location_id;
    use crate::language::{detect_review_language, split_google_translation};
    use axum::{
        extract::{Path as AxumPath, Query as AxumQuery},
        routing::{get, post},
        Json,
    };
    use std::io::Write;
    use std::sync::atomic::{AtomicUsize, Ordering};

    static TEST_IDX: AtomicUsize = AtomicUsize::new(1);

    fn temp_test_dir(tag: &str) -> PathBuf {
        let idx = TEST_IDX.fetch_add(1, Ordering::SeqCst);
        let p = std::env::temp_dir().join(format!(
            "mybestreviews_test_{}_{}_{}",
            tag,
            std::process::id(),
            idx
        ));
        let _ = std::fs::remove_dir_all(&p);
        std::fs::create_dir_all(&p).unwrap();
        p
    }

    #[test]
    fn test_activation_codes_encryption_and_unlock() {
        let secret_key = "sk-or-v1-family-master-key-9988776655";
        let codes = vec![
            "Nonna Bakery=NONNA-BAKERY-2026".to_string(),
            "Uncle Gelato=UNCLE_GELATO_77".to_string(),
            "CAFE1234".to_string(),
        ];

        let bundle = create_activation_bundle(secret_key, &codes, Some("typesafe/jev-1.14")).unwrap();
        assert_eq!(bundle.slots.len(), 3);

        let serialized = serde_json::to_string_pretty(&bundle).unwrap();
        assert!(
            !serialized.contains(secret_key),
            "Plaintext OpenRouter API key must NEVER appear in activation_bundle.json"
        );

        // Case, whitespace, and dash normalization
        let (k1, lbl1) = unlock_bundle_with_code(&bundle, "  nonna bakery 2026 ").unwrap();
        assert_eq!(k1, secret_key);
        assert_eq!(lbl1, "Nonna Bakery");

        let (k2, lbl2) = unlock_bundle_with_code(&bundle, "uncle-gelato-77").unwrap();
        assert_eq!(k2, secret_key);
        assert_eq!(lbl2, "Uncle Gelato");

        assert!(unlock_bundle_with_code(&bundle, "WRONG-CODE-999").is_err());

        // Verify local persistence across ActivationManager restarts
        let dir = temp_test_dir("activation_persist");
        let mgr1 = ActivationManager::new_with_bundle(&dir, Some(bundle.clone()));
        assert!(!mgr1.get_status().unlocked);
        let st = mgr1.activate_with_code("cafe-1234").unwrap();
        assert!(st.unlocked);
        assert_eq!(mgr1.get_api_key().as_deref(), Some(secret_key));

        let mgr2 = ActivationManager::new_with_bundle(&dir, Some(bundle));
        assert!(mgr2.get_status().unlocked);
        assert_eq!(mgr2.get_api_key().as_deref(), Some(secret_key));

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn test_google_translation_split_and_offline_language_detection() {
        let raw_a = "Ottimo caffè e brioche calde!\n\n(Translated by Google)\nGreat coffee and warm croissants!";
        let (orig_a, trans_a) = split_google_translation(raw_a);
        assert_eq!(orig_a, "Ottimo caffè e brioche calde!");
        assert_eq!(trans_a.as_deref(), Some("Great coffee and warm croissants!"));
        assert_eq!(detect_review_language(&orig_a, None), "it");

        let raw_b = "(Translated by Google)\nAdorable welcome and artisanal gelato!\n\n(Original)\nTrès bon accueil et glaces artisanales délicieuses !";
        let (orig_b, trans_b) = split_google_translation(raw_b);
        assert_eq!(orig_b, "Très bon accueil et glaces artisanales délicieuses !");
        assert_eq!(
            trans_b.as_deref(),
            Some("Adorable welcome and artisanal gelato!")
        );
        assert_eq!(detect_review_language(&orig_b, None), "fr");

        // Short storefront review language detection across EN / DE / ES / universal 1-word
        assert_eq!(
            detect_review_language("Great coffee and very friendly staff!", None),
            "en"
        );
        assert_eq!(
            detect_review_language("Sehr lecker und freundliche Bedienung!", None),
            "de"
        );
        assert_eq!(
            detect_review_language("Muy rico todo y excelente atención!", None),
            "es"
        );
        assert_eq!(detect_review_language("Top!", None), "und");
        // Reviews under 5 words always go to "und" ("Short"), even with a platform hint
        assert_eq!(
            detect_review_language("Good coffee, nice place.", Some("en")),
            "und"
        );
        assert_eq!(
            detect_review_language("Ottimo caffè, bravi!", Some("it")),
            "und"
        );
        // Language display names cover all detected European/global languages without falling back to "Other"
        for (code, expected) in [
            ("fi", "Suomi"),
            ("ro", "Română"),
            ("cs", "Čeština"),
            ("hu", "Magyar"),
            ("no", "Norsk"),
            ("tr", "Türkçe"),
            ("und", "Short"),
        ] {
            assert_eq!(crate::language::language_display_name(code), expected);
        }
    }

    #[tokio::test]
    async fn test_google_takeout_zip_import_exits_demo_and_removes_watermark() {
        let dir = temp_test_dir("gtakeout_zip");
        let state = AppState::new(Some(dir.clone()), true).unwrap();

        // 1. Initially Google Maps is in Demo Mode with watermark
        let ws_demo = dispatch_api_request(&state, "GET", "/api/workspace?platform=google_maps", None)
            .await
            .unwrap();
        assert_eq!(ws_demo["profile"]["mode"], "demo");
        assert_eq!(ws_demo["render"]["fit_report"]["is_demo_watermarked"], true);
        assert!(ws_demo["render"]["main_poster_svg"]
            .as_str()
            .unwrap()
            .contains("DEMO MODE"));

        // 2. Build a realistic Google Takeout .zip archive in memory
        let mut zip_buf = std::io::Cursor::new(Vec::new());
        {
            let mut zip_writer = zip::ZipWriter::new(&mut zip_buf);
            let opts = zip::write::SimpleFileOptions::default();

            zip_writer
                .start_file(
                    "Takeout/Google Business Profile/Locations/Panificio Nonna Rosa/data.json",
                    opts,
                )
                .unwrap();
            zip_writer
                .write_all(
                    serde_json::to_string(&json!({
                        "title": "Panificio Nonna Rosa",
                        "categories": { "primaryCategory": { "displayName": "Artisan Sourdough Bakery" } },
                        "metadata": { "newReviewUri": "https://search.google.com/local/writereview?placeid=ChIJNonnaRosa123" }
                    }))
                    .unwrap()
                    .as_bytes(),
                )
                .unwrap();

            zip_writer
                .start_file(
                    "Takeout/Google Business Profile/Locations/Panificio Nonna Rosa/reviews.json",
                    opts,
                )
                .unwrap();
            zip_writer
                .write_all(
                    serde_json::to_string(&json!({
                        "reviews": [
                            {
                                "reviewId": "rev_101",
                                "reviewer": { "displayName": "Marco Bellini" },
                                "starRating": "FIVE",
                                "comment": "Pane a lievitazione naturale straordinario e focaccia croccante!\n\n(Translated by Google)\nExtraordinary sourdough bread and crispy focaccia!",
                                "createTime": "2026-11-12T09:30:00Z",
                                "reviewReply": {
                                    "comment": "Grazie mille Marco!",
                                    "updateTime": "2026-11-12T14:00:00Z"
                                }
                            },
                            {
                                "reviewId": "rev_102",
                                "reviewer": { "displayName": "Emily Carter" },
                                "starRating": "FIVE",
                                "comment": "Best warm rosemary focaccia and friendly family service right near the station.",
                                "createTime": "2026-11-19T11:15:00Z"
                            }
                        ]
                    }))
                    .unwrap()
                    .as_bytes(),
                )
                .unwrap();
            zip_writer.finish().unwrap();
        }

        let zip_b64 = B64.encode(zip_buf.into_inner());
        let ws_live = dispatch_api_request(
            &state,
            "POST",
            "/api/ingest/google-takeout",
            Some(json!({
                "file_name": "takeout-20261222.zip",
                "bytes_b64": zip_b64
            })),
        )
        .await
        .unwrap();

        assert_eq!(ws_live["profile"]["mode"], "live");
        assert_eq!(ws_live["profile"]["store_name"], "Panificio Nonna Rosa");
        assert_eq!(ws_live["profile"]["live_review_count"], 2);
        assert_eq!(ws_live["render"]["fit_report"]["is_demo_watermarked"], false);

        // Tab 0 ("Main Display (English)") auto-picked the English live review without watermark
        let live_svg_en = ws_live["render"]["main_poster_svg"].as_str().unwrap();
        assert!(!live_svg_en.contains("DEMO MODE — FAKE SAMPLE DATA"));
        assert!(live_svg_en.contains("Panificio Nonna Rosa"));
        assert!(live_svg_en.contains("rosemary focaccia"));

        // Tab 1 ("Vetrina Italiano") auto-picked the Italian live review in pure original Italian (without Google's translation)
        let it_tab_id = ws_live["tabs"].as_array().unwrap()[1]["id"].as_i64().unwrap();
        let ws_live_it = dispatch_api_request(
            &state,
            "GET",
            &format!("/api/workspace?platform=google_maps&tab_id={}", it_tab_id),
            None,
        )
        .await
        .unwrap();
        let live_svg_it = ws_live_it["render"]["main_poster_svg"].as_str().unwrap();
        assert!(!live_svg_it.contains("DEMO MODE — FAKE SAMPLE DATA"));
        assert!(live_svg_it.contains("lievitazione naturale"));
        assert!(live_svg_it.contains("croccante!"));
        assert!(!live_svg_it.contains("Extraordinary sourdough"));

        // Verify Tripadvisor tab remained completely isolated in its own Demo state!
        let ws_ta = dispatch_api_request(&state, "GET", "/api/workspace?platform=tripadvisor", None)
            .await
            .unwrap();
        assert_eq!(ws_ta["profile"]["mode"], "demo");

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[tokio::test]
    async fn test_mock_tripadvisor_api_google_business_api_and_openrouter_jev_scoring() {
        assert_eq!(
            extract_tripadvisor_location_id(
                "https://www.tripadvisor.com/Restaurant_Review-g187849-d1948273-Reviews-Osteria_Belvedere.html"
            )
            .unwrap(),
            "1948273"
        );

        let jev_calls = Arc::new(AtomicUsize::new(0));
        let jev_calls_clone = Arc::clone(&jev_calls);

        let mock_router = Router::new()
            // Mock Google Business Accounts, Locations & Paginated Reviews v4
            .route(
                "/google/accounts",
                get(|| async {
                    Json(json!({ "accounts": [{ "name": "accounts/999" }] }))
                }),
            )
            .route(
                "/google/accounts/999/locations",
                get(|| async {
                    Json(json!({
                        "locations": [{
                            "name": "locations/777",
                            "title": "Gelateria Centrale",
                            "metadata": { "newReviewUri": "https://g.page/r/CentralGelato/review" }
                        }]
                    }))
                }),
            )
            .route(
                "/google/accounts/999/locations/777/reviews",
                get(|AxumQuery(params): AxumQuery<HashMap<String, String>>| async move {
                    if params.get("pageToken").map(|s| s.as_str()) == Some("page2") {
                        Json(json!({
                            "reviews": [{
                                "reviewId": "gbp_2",
                                "reviewer": { "displayName": "Lucia Conti" },
                                "starRating": "FIVE",
                                "comment": "Pistacchio tostato incredibile e coni croccantissimi!",
                                "createTime": "2026-12-01T15:00:00Z"
                            }]
                        }))
                    } else {
                        Json(json!({
                            "averageRating": 4.9,
                            "totalReviewCount": 85,
                            "nextPageToken": "page2",
                            "reviews": [{
                                "reviewId": "gbp_1",
                                "reviewer": { "displayName": "Arthur Pendelton" },
                                "starRating": "FIVE",
                                "comment": "Creamy small-batch hazelnut gelato made fresh every morning.",
                                "createTime": "2026-11-28T12:00:00Z"
                            }]
                        }))
                    }
                }),
            )
            // Mock Tripadvisor Content API v1
            .route(
                "/ta/location/{loc_id}/details",
                get(|AxumPath(loc_id): AxumPath<String>| async move {
                    Json(json!({
                        "location_id": loc_id,
                        "name": "Trattoria San Marco",
                        "rating": "4.8",
                        "num_reviews": "312",
                        "write_review": "https://www.tripadvisor.com/UserReviewEdit-d1948273"
                    }))
                }),
            )
            .route(
                "/ta/location/{loc_id}/reviews",
                get(
                    |AxumPath(_loc_id): AxumPath<String>,
                     AxumQuery(params): AxumQuery<HashMap<String, String>>| async move {
                        let lang = params.get("language").cloned().unwrap_or_default();
                        match lang.as_str() {
                            "en" => Json(json!({
                                "data": [{
                                    "id": 5001,
                                    "lang": "en",
                                    "rating": 5,
                                    "published_date": "2026-11-15T20:00:00Z",
                                    "title": "Unforgettable handmade pasta",
                                    "text": "Fresh tagliatelle with white truffle and warm family hospitality.",
                                    "user": { "username": "EmmaW_London" }
                                }]
                            })),
                            "it" => Json(json!({
                                "data": [{
                                    "id": 5002,
                                    "lang": "it",
                                    "rating": 5,
                                    "published_date": "2026-11-18T21:00:00Z",
                                    "title": "Cucina vera",
                                    "text": "Pasta fatta in casa eccezionale e servizio impeccabile.",
                                    "user": { "username": " MatteoR " }
                                }]
                            })),
                            _ => Json(json!({ "data": [] })),
                        }
                    },
                ),
            )
            // Mock OpenRouter TypeSafe Jev Decisions API
            .route(
                "/openrouter/decisions",
                post(move |Json(body): Json<Value>| {
                    let counter = Arc::clone(&jev_calls_clone);
                    async move {
                        counter.fetch_add(1, Ordering::SeqCst);
                        assert_eq!(body["model"], "typesafe/jev-1.14");
                        let qs = body["questions"].as_object().unwrap();
                        let mut answers = serde_json::Map::new();
                        for k in qs.keys() {
                            if k == "q_specialty" {
                                answers.insert(
                                    k.clone(),
                                    json!({ "type": "noul", "noul": 0.94, "confidence": 0.95 }),
                                );
                            } else {
                                answers.insert(
                                    k.clone(),
                                    json!({
                                        "type": "score",
                                        "probabilities": [0.01, 0.04, 0.20, 0.75],
                                        "confidence": 0.91
                                    }),
                                );
                            }
                        }
                        Json(json!({ "model": "typesafe/jev-1.14", "answers": answers }))
                    }
                }),
            );

        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        tokio::spawn(async move {
            let _ = axum::serve(listener, mock_router).await;
        });

        let dir = temp_test_dir("mock_apis_and_jev");
        let bundle = create_activation_bundle(
            "sk-or-v1-test-key",
            &["FAMILY-PASS-2026".to_string()],
            Some("typesafe/jev-1.14"),
        )
        .unwrap();
        let mut state = AppState::new_with_bundle(Some(dir.clone()), true, Some(bundle)).unwrap();
        state.google_api_base_override = Some(format!("http://{}/google", addr));
        state.tripadvisor_api_base_override = Some(format!("http://{}/ta", addr));
        state.jev_endpoint_override = Some(format!("http://{}/openrouter/decisions", addr));

        // 1. Sync Google Business Profile via mock OAuth token (verifies multi-page pagination!)
        let g_ws = dispatch_api_request(
            &state,
            "POST",
            "/api/ingest/google-oauth",
            Some(json!({ "access_token": "ya29.mock_business_owner_token" })),
        )
        .await
        .unwrap();
        assert_eq!(g_ws["profile"]["mode"], "live");
        assert_eq!(g_ws["profile"]["store_name"], "Gelateria Centrale");
        assert_eq!(g_ws["profile"]["total_review_count"], 85);
        assert_eq!(g_ws["profile"]["live_review_count"], 2);

        // 2. Sync Tripadvisor via mock Content API across languages using full URL
        let ta_ws = dispatch_api_request(
            &state,
            "POST",
            "/api/ingest/tripadvisor-api",
            Some(json!({
                "api_key": "ta_key_123",
                "location_id_or_url": "https://www.tripadvisor.com/Restaurant_Review-g187849-d1948273-Reviews-Trattoria.html",
                "languages": ["en", "it", "fr"]
            })),
        )
        .await
        .unwrap();
        assert_eq!(ta_ws["profile"]["mode"], "live");
        assert_eq!(ta_ws["profile"]["store_name"], "Trattoria San Marco");
        assert_eq!(ta_ws["profile"]["live_review_count"], 2);

        // 3. Unlock AI Ranking with family activation code & score Tripadvisor reviews with Jev
        dispatch_api_request(
            &state,
            "POST",
            "/api/activation/unlock",
            Some(json!({ "code": "family pass 2026" })),
        )
        .await
        .unwrap();

        let scored_ws = dispatch_api_request(
            &state,
            "POST",
            "/api/jev/score",
            Some(json!({
                "platform": "tripadvisor",
                "specialty_prompt": "handmade pasta"
            })),
        )
        .await
        .unwrap();
        assert_eq!(scored_ws["score_report"]["evaluated_count"], 2);
        assert_eq!(jev_calls.load(Ordering::SeqCst), 2);

        // Second scoring call with same specialty prompt uses SQLite cache -> 0 new API calls!
        let cached_ws = dispatch_api_request(
            &state,
            "POST",
            "/api/jev/score",
            Some(json!({
                "platform": "tripadvisor",
                "specialty_prompt": "handmade pasta"
            })),
        )
        .await
        .unwrap();
        assert_eq!(cached_ws["score_report"]["evaluated_count"], 0);
        assert_eq!(cached_ws["score_report"]["cached_skipped_count"], 2);
        assert_eq!(jev_calls.load(Ordering::SeqCst), 2);

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[tokio::test]
    async fn test_templates_qr_toggle_saved_tabs_and_vector_pdf_export() {
        let dir = temp_test_dir("templates_and_pdf");
        let state = AppState::new(Some(dir.clone()), true).unwrap();

        let ws = dispatch_api_request(&state, "GET", "/api/workspace?platform=google_maps", None)
            .await
            .unwrap();
        let tab_id = ws["active_tab"]["id"].as_i64().unwrap();
        let selected_ids: Vec<i64> = serde_json::from_value(
            ws["active_tab"]["selected_review_ids"].clone(),
        )
        .unwrap();
        assert!(selected_ids.len() >= 3);

        // Reorder selected reviews manually (reverse order) and hide QR from main poster
        let mut reversed_ids = selected_ids.clone();
        reversed_ids.reverse();

        for template in ["classic_grid", "split_sidebar", "spotlight_hero"] {
            for (fmt, orient) in [("a4", "portrait"), ("letter", "landscape"), ("screen", "landscape")] {
                let updated = dispatch_api_request(
                    &state,
                    "PUT",
                    "/api/tabs",
                    Some(json!({
                        "id": tab_id,
                        "selected_review_ids": reversed_ids,
                        "layout": {
                            "template": template,
                            "page_format": fmt,
                            "orientation": orient,
                            "header_size": "large",
                            "font_mode": "auto_fit",
                            "manual_font_pt": 12.0,
                            "show_qr_on_main": false,
                            "show_owner_replies": true,
                            "use_google_translation": false
                        }
                    })),
                )
                .await
                .unwrap();

                assert_eq!(updated["render"]["fit_report"]["fits_on_single_page"], true);
                let main_svg = updated["render"]["main_poster_svg"].as_str().unwrap();
                let qr_svg = updated["render"]["standalone_qr_svg"].as_str().unwrap();

                // Main poster omits QR callout when show_qr_on_main == false, while standalone QR card still has it!
                assert!(!main_svg.contains("Leave us a review"));
                assert!(qr_svg.contains("Leave us a review"));

                // Every selected review's full text appears uncut in the poster
                for sel in updated["selected_reviews"].as_array().unwrap() {
                    let first_word = sel["original_text"]
                        .as_str()
                        .unwrap()
                        .split_whitespace()
                        .next()
                        .unwrap();
                    let last_word = sel["original_text"]
                        .as_str()
                        .unwrap()
                        .split_whitespace()
                        .last()
                        .unwrap()
                        .trim_end_matches(['!', '.', ',']);
                    assert!(main_svg.contains(first_word));
                    assert!(main_svg.contains(last_word));
                }
            }
        }

        // Export both Main Poster PDF and Separate QR Card PDF and verify valid %PDF- vector documents
        for target in ["main_poster", "qr_card"] {
            let exp = dispatch_api_request(
                &state,
                "POST",
                "/api/export",
                Some(json!({
                    "platform": "google_maps",
                    "tab_id": tab_id,
                    "target": target,
                    "format": "pdf"
                })),
            )
            .await
            .unwrap();
            let pdf_bytes = B64.decode(exp["bytes_b64"].as_str().unwrap()).unwrap();
            assert!(pdf_bytes.starts_with(b"%PDF-"));
            assert!(pdf_bytes.len() > 2_000);
            assert!(PathBuf::from(exp["saved_path"].as_str().unwrap()).exists());
        }

        // Verify extreme manual font size triggers overflow warning cleanly
        let overflow_ws = dispatch_api_request(
            &state,
            "PUT",
            "/api/tabs",
            Some(json!({
                "id": tab_id,
                "selected_review_ids": reversed_ids,
                "layout": {
                    "template": "classic_grid",
                    "page_format": "a4",
                    "orientation": "portrait",
                    "header_size": "hero",
                    "font_mode": "manual",
                    "manual_font_pt": 22.0,
                    "show_qr_on_main": true,
                    "show_owner_replies": false,
                    "use_google_translation": false
                }
            })),
        )
        .await
        .unwrap();
        assert_eq!(
            overflow_ws["render"]["fit_report"]["fits_on_single_page"],
            false
        );
        assert!(overflow_ws["render"]["fit_report"]["warning_message"]
            .as_str()
            .is_some());

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[tokio::test]
    async fn test_language_scoped_jev_scoring_and_stateless_tester() {
        let jev_seen_langs = Arc::new(std::sync::Mutex::new(Vec::<String>::new()));
        let jev_seen_clone = Arc::clone(&jev_seen_langs);

        let mock_router = Router::new().route(
            "/openrouter/decisions",
            post(move |Json(body): Json<Value>| {
                let seen = Arc::clone(&jev_seen_clone);
                async move {
                    let lang = body["state"]["language"]
                        .as_str()
                        .unwrap_or("")
                        .to_string();
                    seen.lock().unwrap().push(lang);
                    let qs = body["questions"].as_object().unwrap();
                    let mut answers = serde_json::Map::new();
                    for k in qs.keys() {
                        if k == "q_specialty" {
                            answers.insert(
                                k.clone(),
                                json!({ "type": "noul", "noul": 0.89, "confidence": 0.91 }),
                            );
                        } else {
                            answers.insert(
                                k.clone(),
                                json!({
                                    "type": "score",
                                    "probabilities": [0.02, 0.08, 0.25, 0.65],
                                    "confidence": 0.88
                                }),
                            );
                        }
                    }
                    Json(json!({ "model": "typesafe/jev-1.14", "answers": answers }))
                }
            }),
        );

        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        tokio::spawn(async move {
            let _ = axum::serve(listener, mock_router).await;
        });

        let dir = temp_test_dir("lang_scoped_jev_tester");
        let bundle = create_activation_bundle(
            "sk-or-v1-test-key",
            &["FAMILY-TEST-2026".to_string()],
            Some("typesafe/jev-1.14"),
        )
        .unwrap();
        let mut state = AppState::new_with_bundle(Some(dir.clone()), true, Some(bundle)).unwrap();
        state.jev_endpoint_override = Some(format!("http://{}/openrouter/decisions", addr));

        // 1. Offline language detection in /api/jev/test works with ZERO API key!
        let offline_res = dispatch_api_request(
            &state,
            "POST",
            "/api/jev/test",
            Some(json!({
                "platform": "google_maps",
                "custom_text": "Gelato al pistacchio buonissimo e personale gentilissimo!\n\n(Translated by Google)\nDelicious pistachio gelato and super friendly staff!",
                "rating": 5.0,
                "run_live_jev": false
            })),
        )
        .await
        .unwrap();
        assert_eq!(offline_res["test_result"]["live_jev_ran"], false);
        assert_eq!(offline_res["test_result"]["detected_lang"], "it");
        assert_eq!(
            offline_res["test_result"]["original_text"],
            "Gelato al pistacchio buonissimo e personale gentilissimo!"
        );
        assert_eq!(
            offline_res["test_result"]["translated_text"],
            "Delicious pistachio gelato and super friendly staff!"
        );

        // 2. Unlock AI and verify language-scoped Jev scoring ONLY evaluates Italian reviews
        dispatch_api_request(
            &state,
            "POST",
            "/api/activation/unlock",
            Some(json!({ "code": "family-test-2026" })),
        )
        .await
        .unwrap();

        let score_it = dispatch_api_request(
            &state,
            "POST",
            "/api/jev/score",
            Some(json!({
                "platform": "google_maps",
                "languages": ["it"]
            })),
        )
        .await
        .unwrap();
        let seen_langs = jev_seen_langs.lock().unwrap().clone();
        assert!(!seen_langs.is_empty());
        assert!(
            seen_langs.iter().all(|l| l == "it"),
            "Language-scoped scoring must only send Italian reviews, got: {:?}",
            seen_langs
        );
        assert_eq!(
            score_it["score_report"]["evaluated_count"].as_u64().unwrap() as usize,
            seen_langs.len()
        );

        // 3. Verify live /api/jev/test returns all 4 query breakdowns + preset scores without mutating DB
        let live_test = dispatch_api_request(
            &state,
            "POST",
            "/api/jev/test",
            Some(json!({
                "platform": "google_maps",
                "custom_text": "Warm flaky almond croissant and rich espresso every single morning.",
                "rating": 5.0,
                "specialty_prompt": "espresso",
                "run_live_jev": true
            })),
        )
        .await
        .unwrap();
        let tr = &live_test["test_result"];
        assert_eq!(tr["live_jev_ran"], true);
        assert_eq!(tr["detected_lang"], "en");
        let queries = tr["queries"].as_array().unwrap();
        assert_eq!(queries.len(), 4);
        assert_eq!(queries[0]["key"], "q_clarity");
        assert_eq!(queries[0]["levels"].as_array().unwrap().len(), 4);
        assert_eq!(queries[3]["key"], "q_specialty");
        assert_eq!(queries[3]["query_type"], "noul");
        assert!(tr["preset_scores"]["best_overall"].as_f64().is_some());
        assert!(tr["request_payload"]["questions"].is_object());

        // 4. Verify per-language rank metadata (lang_rank, lang_total) is populated on ranked reviews
        let ws = dispatch_api_request(&state, "GET", "/api/workspace?platform=google_maps", None)
            .await
            .unwrap();
        let tab_id = ws["active_tab"]["id"].as_i64().unwrap();
        let mixed_ws = dispatch_api_request(
            &state,
            "PUT",
            "/api/tabs",
            Some(json!({
                "id": tab_id,
                "filters": {
                    "languages": [],
                    "min_rating": 4.0,
                    "date_preset": "all",
                    "ranking_preset": "best_overall",
                    "specialty_prompt": "",
                    "hide_empty_text": true
                }
            })),
        )
        .await
        .unwrap();
        let ranked = mixed_ws["ranked_reviews"].as_array().unwrap();
        let first_en = ranked.iter().find(|r| r["detected_lang"] == "en").unwrap();
        let first_it = ranked.iter().find(|r| r["detected_lang"] == "it").unwrap();
        assert_eq!(first_en["lang_rank"], 1);
        assert_eq!(first_it["lang_rank"], 1);
        assert!(first_en["lang_total"].as_u64().unwrap() >= 4);
        assert!(first_it["lang_total"].as_u64().unwrap() >= 3);

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[tokio::test]
    async fn test_no_qr_reclaims_space_and_demo_dataset_has_three_languages_with_bad_reviews() {
        let dir = temp_test_dir("no_qr_layout_and_demo_sets");
        let state = AppState::new(Some(dir.clone()), true).unwrap();

        // 1. Verify both Google Maps and Tripadvisor have >= 10 demo reviews in 3 languages (en, it, fr),
        //    each with 2..=3 bad reviews (rating <= 2.0), and shared content across platforms.
        let mut texts_by_platform: HashMap<&str, Vec<String>> = HashMap::new();
        for plat_str in ["google_maps", "tripadvisor"] {
            let plat = Platform::from_str_lossy(plat_str).unwrap();
            let reviews = state.db.list_reviews_raw(plat, true).unwrap();
            let mut by_lang: HashMap<String, Vec<&Review>> = HashMap::new();
            for r in &reviews {
                by_lang.entry(r.detected_lang.clone()).or_default().push(r);
            }
            assert!(
                by_lang.contains_key("und"),
                "Expected <5-word demo reviews to be bucketed into 'und' (Short) on {}",
                plat_str
            );
            assert_eq!(
                by_lang.len(),
                4,
                "Expected 3 demo languages (en, it, fr) + 'und' (Short) on {}",
                plat_str
            );
            for lang in ["en", "it", "fr"] {
                let set = by_lang.get(lang).expect("Missing expected language set");
                assert!(
                    set.len() >= 10,
                    "Expected at least 10 demo reviews for '{}' on {}, got {}",
                    lang,
                    plat_str,
                    set.len()
                );
                let bad_count = set.iter().filter(|r| r.rating <= 2.0).count();
                assert!(
                    (2..=3).contains(&bad_count),
                    "Expected 2 or 3 bad reviews for '{}' on {}, got {}",
                    lang,
                    plat_str,
                    bad_count
                );
            }
            let mut sorted_texts: Vec<String> = reviews.iter().map(|r| r.original_text.clone()).collect();
            sorted_texts.sort();
            texts_by_platform.insert(plat_str, sorted_texts);
        }
        assert_eq!(
            texts_by_platform["google_maps"],
            texts_by_platform["tripadvisor"],
            "Google Maps and Tripadvisor demo reviews should share the same content"
        );

        // 2. Verify disabling QR reclaims header/sidebar space for reviews across all templates & orientations
        let ws = dispatch_api_request(&state, "GET", "/api/workspace?platform=google_maps", None)
            .await
            .unwrap();
        let tab_id = ws["active_tab"]["id"].as_i64().unwrap();
        let all_en_good_ids: Vec<i64> = state
            .db
            .list_reviews_raw(Platform::GoogleMaps, true)
            .unwrap()
            .into_iter()
            .filter(|r| r.detected_lang == "en" && r.rating >= 4.0)
            .take(8)
            .map(|r| r.id)
            .collect();
        assert_eq!(all_en_good_ids.len(), 8);

        for template in ["classic_grid", "spotlight_hero"] {
            for orient in ["portrait", "landscape"] {
                let with_qr = dispatch_api_request(
                    &state,
                    "PUT",
                    "/api/tabs",
                    Some(json!({
                        "id": tab_id,
                        "selected_review_ids": all_en_good_ids,
                        "layout": {
                            "template": template,
                            "page_format": "a4",
                            "orientation": orient,
                            "header_size": "standard",
                            "font_mode": "auto_fit",
                            "manual_font_pt": 11.5,
                            "show_qr_on_main": true,
                            "show_owner_replies": false,
                            "use_google_translation": false
                        }
                    })),
                )
                .await
                .unwrap();

                let without_qr = dispatch_api_request(
                    &state,
                    "PUT",
                    "/api/tabs",
                    Some(json!({
                        "id": tab_id,
                        "selected_review_ids": all_en_good_ids,
                        "layout": {
                            "template": template,
                            "page_format": "a4",
                            "orientation": orient,
                            "header_size": "standard",
                            "font_mode": "auto_fit",
                            "manual_font_pt": 11.5,
                            "show_qr_on_main": false,
                            "show_owner_replies": false,
                            "use_google_translation": false
                        }
                    })),
                )
                .await
                .unwrap();

                let avail_with = with_qr["render"]["fit_report"]["available_height_pt"]
                    .as_f64()
                    .unwrap();
                let avail_without = without_qr["render"]["fit_report"]["available_height_pt"]
                    .as_f64()
                    .unwrap();
                assert!(
                    avail_without > avail_with + 25.0,
                    "Expected compact no-QR header to reclaim >25pt in {}/{}: with={} without={}",
                    template,
                    orient,
                    avail_with,
                    avail_without
                );
                assert_eq!(without_qr["render"]["fit_report"]["fits_on_single_page"], true);
            }
        }

        // 3. In split_sidebar, the store card (+ optional QR) adapts to its content instead of taking
        //    a full-height column, so reviews flow beside and underneath it in both portrait & landscape.
        for orient in ["portrait", "landscape"] {
            let with_qr = dispatch_api_request(
                &state,
                "PUT",
                "/api/tabs",
                Some(json!({
                    "id": tab_id,
                    "selected_review_ids": all_en_good_ids,
                    "layout": {
                        "template": "split_sidebar",
                        "page_format": "a4",
                        "orientation": orient,
                        "header_size": "standard",
                        "font_mode": "auto_fit",
                        "manual_font_pt": 11.5,
                        "show_qr_on_main": true,
                        "show_owner_replies": false,
                        "use_google_translation": false
                    }
                })),
            )
            .await
            .unwrap();

            let without_qr = dispatch_api_request(
                &state,
                "PUT",
                "/api/tabs",
                Some(json!({
                    "id": tab_id,
                    "selected_review_ids": all_en_good_ids,
                    "layout": {
                        "template": "split_sidebar",
                        "page_format": "a4",
                        "orientation": orient,
                        "header_size": "standard",
                        "font_mode": "auto_fit",
                        "manual_font_pt": 11.5,
                        "show_qr_on_main": false,
                        "show_owner_replies": false,
                        "use_google_translation": false
                    }
                })),
            )
            .await
            .unwrap();

            assert_eq!(with_qr["render"]["fit_report"]["fits_on_single_page"], true);
            assert_eq!(without_qr["render"]["fit_report"]["fits_on_single_page"], true);
            assert!(with_qr["render"]["main_poster_svg"].as_str().unwrap().contains("Leave us a review"));
            assert!(!without_qr["render"]["main_poster_svg"].as_str().unwrap().contains("Leave us a review"));
            let font_with = with_qr["render"]["fit_report"]["effective_font_pt"]
                .as_f64()
                .unwrap();
            let font_without = without_qr["render"]["fit_report"]["effective_font_pt"]
                .as_f64()
                .unwrap();
            assert!(
                font_with >= 10.5 && font_without >= 10.5,
                "Expected adaptive split_sidebar to fit 8 reviews comfortably in {}: with={} without={}",
                orient,
                font_with,
                font_without
            );
        }

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[tokio::test]
    async fn test_language_flags_and_card_slot_geometry_and_pdf() {
        let dir = temp_test_dir("flags_and_slots");
        let state = AppState::new(Some(dir.clone()), true).unwrap();

        let all_demo = state
            .db
            .list_reviews_raw(Platform::GoogleMaps, true)
            .unwrap();
        let en_id = all_demo.iter().find(|r| r.detected_lang == "en" && r.rating >= 5.0).unwrap().id;
        let it_id = all_demo.iter().find(|r| r.detected_lang == "it" && r.rating >= 5.0).unwrap().id;
        let fr_id = all_demo.iter().find(|r| r.detected_lang == "fr" && r.rating >= 5.0).unwrap().id;

        let ws = dispatch_api_request(&state, "GET", "/api/workspace?platform=google_maps", None)
            .await
            .unwrap();
        let tab_id = ws["active_tab"]["id"].as_i64().unwrap();

        // 1. Default show_language_flags == true renders vector flags for en, it, fr and exports valid PDF
        for template in ["classic_grid", "split_sidebar", "spotlight_hero"] {
            let updated = dispatch_api_request(
                &state,
                "PUT",
                "/api/tabs",
                Some(json!({
                    "id": tab_id,
                    "selected_review_ids": [en_id, it_id, fr_id],
                    "layout": {
                        "template": template,
                        "page_format": "a4",
                        "orientation": "portrait",
                        "header_size": "standard",
                        "font_mode": "auto_fit",
                        "manual_font_pt": 11.5,
                        "show_qr_on_main": true,
                        "show_owner_replies": false,
                        "use_google_translation": false,
                        "show_language_flags": true
                    }
                })),
            )
            .await
            .unwrap();

            let svg = updated["render"]["main_poster_svg"].as_str().unwrap();
            assert!(svg.contains(r#"class="poster-lang-flag" data-lang="en""#));
            assert!(svg.contains(r#"class="poster-lang-flag" data-lang="it""#));
            assert!(svg.contains(r#"class="poster-lang-flag" data-lang="fr""#));

            let slots = updated["render"]["card_slots"].as_array().unwrap();
            assert_eq!(slots.len(), 3);
            assert_eq!(slots[0]["review_id"].as_i64().unwrap(), en_id);
            assert_eq!(slots[1]["review_id"].as_i64().unwrap(), it_id);
            assert_eq!(slots[2]["review_id"].as_i64().unwrap(), fr_id);

            let region = &updated["render"]["cards_region"];
            assert!(region["width_pt"].as_f64().unwrap() > 400.0);
            assert!(region["column_width_pt"].as_f64().unwrap() > 150.0);

            if template == "spotlight_hero" {
                assert_eq!(slots[0]["is_spotlight"], true);
                assert!(
                    (slots[0]["width_pt"].as_f64().unwrap() - region["width_pt"].as_f64().unwrap()).abs()
                        < 0.5
                );
                assert_eq!(slots[1]["is_spotlight"], false);
            }

            let pdf_bytes = convert_svg_to_vector_pdf(svg).unwrap();
            assert!(pdf_bytes.starts_with(b"%PDF-"));
        }

        // 2. Disabling show_language_flags omits flags cleanly on the poster SVG
        let no_flags = dispatch_api_request(
            &state,
            "PUT",
            "/api/tabs",
            Some(json!({
                "id": tab_id,
                "selected_review_ids": [en_id, it_id, fr_id],
                "layout": {
                    "template": "classic_grid",
                    "page_format": "a4",
                    "orientation": "portrait",
                    "header_size": "standard",
                    "font_mode": "auto_fit",
                    "manual_font_pt": 11.5,
                    "show_qr_on_main": true,
                    "show_owner_replies": false,
                    "use_google_translation": false,
                    "show_language_flags": false
                }
            })),
        )
        .await
        .unwrap();
        assert!(!no_flags["render"]["main_poster_svg"]
            .as_str()
            .unwrap()
            .contains("poster-lang-flag"));

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[tokio::test]
    async fn test_fast_filter_persistence_and_skip_all_reviews() {
        let dir = temp_test_dir("fast_filter_persist");
        let state = AppState::new(Some(dir.clone()), true).unwrap();

        let ws = dispatch_api_request(&state, "GET", "/api/workspace?platform=google_maps", None)
            .await
            .unwrap();
        let all_reviews = ws["all_reviews"].as_array().expect("all_reviews array present");
        assert!(all_reviews.len() >= 30);
        let tab_id = ws["active_tab"]["id"].as_i64().unwrap();
        let first_rev_id = all_reviews[0]["id"].as_i64().unwrap();

        // 1. persist_only filter update skips poster SVG rendering and full review serialization
        let t0 = std::time::Instant::now();
        let fast_put = dispatch_api_request(
            &state,
            "PUT",
            "/api/tabs",
            Some(json!({
                "id": tab_id,
                "filters": {
                    "languages": ["it", "fr"],
                    "min_rating": 4.0,
                    "date_preset": "all",
                    "ranking_preset": "most_recent",
                    "specialty_prompt": "",
                    "hide_empty_text": true
                },
                "persist_only": true
            })),
        )
        .await
        .unwrap();
        let elapsed_persist = t0.elapsed();
        assert_eq!(fast_put["ok"], true);
        assert!(fast_put.get("render").is_none());
        assert_eq!(
            fast_put["active_tab"]["filters"]["languages"],
            json!(["it", "fr"])
        );
        assert!(
            elapsed_persist.as_millis() < 100,
            "Expected sub-millisecond persist_only tab update, took {:?}",
            elapsed_persist
        );

        // 2. skip_all_reviews=1 on GET /api/workspace omits redundant all_reviews payload while preserving filtered results
        let slim_ws = dispatch_api_request(
            &state,
            "GET",
            &format!("/api/workspace?platform=google_maps&tab_id={}&skip_all_reviews=1", tab_id),
            None,
        )
        .await
        .unwrap();
        assert!(slim_ws.get("all_reviews").is_none());
        let ranked = slim_ws["ranked_reviews"].as_array().unwrap();
        assert!(!ranked.is_empty());
        assert!(ranked
            .iter()
            .all(|r| r["detected_lang"] == "it" || r["detected_lang"] == "fr"));

        // 3. persist_only language override updates SQLite immediately without full workspace rebuild
        let lang_put = dispatch_api_request(
            &state,
            "PUT",
            "/api/reviews/language",
            Some(json!({
                "platform": "google_maps",
                "tab_id": tab_id,
                "review_id": first_rev_id,
                "detected_lang": "de",
                "persist_only": true
            })),
        )
        .await
        .unwrap();
        assert_eq!(lang_put["ok"], true);
        assert_eq!(lang_put["detected_lang"], "de");

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[tokio::test]
    async fn test_qr_demo_vs_live_missing_placeholder_and_export() {
        let dir = temp_test_dir("qr_missing_placeholder");
        let state = AppState::new(Some(dir.clone()), true).unwrap();

        // 1. Initial Demo Mode has a real vector QR code and NO missing placeholder
        let ws_demo = dispatch_api_request(&state, "GET", "/api/workspace?platform=google_maps", None)
            .await
            .unwrap();
        let tab_id = ws_demo["active_tab"]["id"].as_i64().unwrap();
        let demo_main_svg = ws_demo["render"]["main_poster_svg"].as_str().unwrap();
        let demo_qr_svg = ws_demo["render"]["standalone_qr_svg"].as_str().unwrap();
        assert!(demo_main_svg.contains(r#"shape-rendering="crispEdges""#));
        assert!(!demo_main_svg.contains("poster-qr-missing"));
        assert!(demo_qr_svg.contains(r#"shape-rendering="crispEdges""#));
        assert!(!demo_qr_svg.contains("poster-qr-missing"));

        // 2. Exit Demo Mode by importing reviews.json WITHOUT specifying a QR link:
        //    must NOT retain the previous demo QR or generate a fake fallback QR;
        //    must render the missing image placeholder instead!
        let reviews_json = serde_json::to_vec(&json!({
            "title": "Pasticceria Sole",
            "reviews": [{
                "reviewId": "r_sole_1",
                "reviewer": { "displayName": "Chiara Verdi" },
                "starRating": "FIVE",
                "comment": "Sfogliatelle calde meravigliose e caffè espresso impeccabile!",
                "createTime": "2026-12-10T09:00:00Z"
            }]
        }))
        .unwrap();
        let ws_live_no_qr = dispatch_api_request(
            &state,
            "POST",
            "/api/ingest/google-takeout",
            Some(json!({
                "file_name": "reviews.json",
                "bytes_b64": B64.encode(&reviews_json),
                "review_qr_url": "",
                "read_reviews_qr_url": ""
            })),
        )
        .await
        .unwrap();

        assert_eq!(ws_live_no_qr["profile"]["mode"], "live");
        assert_eq!(ws_live_no_qr["profile"]["review_qr_url"], "");
        assert_eq!(ws_live_no_qr["profile"]["read_reviews_qr_url"], "");
        let live_main_svg = ws_live_no_qr["render"]["main_poster_svg"].as_str().unwrap();
        let live_qr_svg = ws_live_no_qr["render"]["standalone_qr_svg"].as_str().unwrap();
        assert!(live_main_svg.contains("poster-qr-missing"));
        assert!(!live_main_svg.contains(r#"shape-rendering="crispEdges""#));
        assert!(live_qr_svg.contains("poster-qr-missing"));
        assert!(!live_qr_svg.contains(r#"shape-rendering="crispEdges""#));

        // Exporting both main poster and standalone QR card PDFs succeeds with missing placeholder rendered
        for target in ["main_poster", "qr_card"] {
            let exp = dispatch_api_request(
                &state,
                "POST",
                "/api/export",
                Some(json!({
                    "platform": "google_maps",
                    "tab_id": tab_id,
                    "target": target,
                    "format": "pdf",
                    "save_to_disk": false
                })),
            )
            .await
            .unwrap();
            let pdf_bytes = B64.decode(exp["bytes_b64"].as_str().unwrap()).unwrap();
            assert!(pdf_bytes.starts_with(b"%PDF-"));
        }

        // 3. Entering an invalid/shitty link keeps showing the missing image placeholder
        for bad_link in [
            "not a url",
            "https://foo",
            "https://mybestreviews.local",
            "http://localhost:8080/review",
            "https://g.page/r/BottegaCaffeGelatoDemo/review",
        ] {
            let ws_bad = dispatch_api_request(
                &state,
                "PUT",
                "/api/store",
                Some(json!({
                    "platform": "google_maps",
                    "tab_id": tab_id,
                    "review_qr_url": bad_link
                })),
            )
            .await
            .unwrap();
            let svg_bad = ws_bad["render"]["main_poster_svg"].as_str().unwrap();
            assert!(
                svg_bad.contains("poster-qr-missing") && !svg_bad.contains(r#"shape-rendering="crispEdges""#),
                "Expected missing placeholder for inappropriate link '{bad_link}'"
            );
        }

        // 4. Setting an appropriate link renders a real QR code
        let ws_good = dispatch_api_request(
            &state,
            "PUT",
            "/api/store",
            Some(json!({
                "platform": "google_maps",
                "tab_id": tab_id,
                "review_qr_url": "https://g.page/r/PasticceriaSoleReal/review"
            })),
        )
        .await
        .unwrap();
        assert!(!ws_good["render"]["main_poster_svg"]
            .as_str()
            .unwrap()
            .contains("poster-qr-missing"));
        assert!(ws_good["render"]["main_poster_svg"]
            .as_str()
            .unwrap()
            .contains(r#"shape-rendering="crispEdges""#));

        // 5. Clearing the link back to empty restores the missing image placeholder (never keeps previous QR!)
        let ws_cleared = dispatch_api_request(
            &state,
            "PUT",
            "/api/store",
            Some(json!({
                "platform": "google_maps",
                "tab_id": tab_id,
                "review_qr_url": ""
            })),
        )
        .await
        .unwrap();
        assert!(ws_cleared["render"]["main_poster_svg"]
            .as_str()
            .unwrap()
            .contains("poster-qr-missing"));
        assert!(!ws_cleared["render"]["main_poster_svg"]
            .as_str()
            .unwrap()
            .contains(r#"shape-rendering="crispEdges""#));

        // 6. Toggling mode back to demo restores demo QR, and switching back to live clears demo QR
        let ws_back_demo = dispatch_api_request(
            &state,
            "PUT",
            "/api/store",
            Some(json!({
                "platform": "google_maps",
                "tab_id": tab_id,
                "mode": "demo"
            })),
        )
        .await
        .unwrap();
        assert!(!ws_back_demo["render"]["main_poster_svg"]
            .as_str()
            .unwrap()
            .contains("poster-qr-missing"));

        let ws_back_live = dispatch_api_request(
            &state,
            "PUT",
            "/api/store",
            Some(json!({
                "platform": "google_maps",
                "tab_id": tab_id,
                "mode": "live"
            })),
        )
        .await
        .unwrap();
        assert_eq!(ws_back_live["profile"]["review_qr_url"], "");
        assert!(ws_back_live["render"]["main_poster_svg"]
            .as_str()
            .unwrap()
            .contains("poster-qr-missing"));

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[tokio::test]
    async fn test_qr_card_previews_and_export_modes_and_shapes() {
        let dir = temp_test_dir("qr_card_modal_export");
        let state = AppState::new(Some(dir.clone()), true).unwrap();

        let ws = dispatch_api_request(&state, "GET", "/api/workspace?platform=google_maps", None)
            .await
            .unwrap();
        let tab_id = ws["active_tab"]["id"].as_i64().unwrap();

        for (shape, expected_vb) in [
            ("portrait", r#"viewBox="0 0 297.64 419.53""#),
            ("landscape", r#"viewBox="0 0 419.53 297.64""#),
            ("square", r#"viewBox="0 0 340.16 340.16""#),
        ] {
            let previews = dispatch_api_request(
                &state,
                "GET",
                &format!("/api/qr-card/previews?platform=google_maps&shape={}", shape),
                None,
            )
            .await
            .unwrap();

            let read_svg = previews["read_svg"].as_str().unwrap();
            let leave_svg = previews["leave_svg"].as_str().unwrap();
            let both_svg = previews["both_svg"].as_str().unwrap();

            assert!(read_svg.contains(expected_vb), "read_svg viewBox mismatch for {shape}");
            assert!(leave_svg.contains(expected_vb), "leave_svg viewBox mismatch for {shape}");
            assert!(both_svg.contains(expected_vb), "both_svg viewBox mismatch for {shape}");

            assert!(read_svg.contains("Read our reviews") && !read_svg.contains("Leave us a review"));
            assert!(leave_svg.contains("Leave us a review") && !leave_svg.contains("Read our reviews"));
            assert!(both_svg.contains("Leave us a review") && both_svg.contains("Read our reviews"));

            for mode in ["read", "leave", "both"] {
                for format in ["pdf", "svg"] {
                    let exp = dispatch_api_request(
                        &state,
                        "POST",
                        "/api/export",
                        Some(json!({
                            "platform": "google_maps",
                            "tab_id": tab_id,
                            "target": "qr_card",
                            "format": format,
                            "qr_mode": mode,
                            "qr_shape": shape,
                            "save_to_disk": false
                        })),
                    )
                    .await
                    .unwrap();

                    let fname = exp["file_name"].as_str().unwrap();
                    assert!(fname.contains(mode), "Expected mode '{mode}' in filename '{fname}'");
                    assert!(fname.contains(shape), "Expected shape '{shape}' in filename '{fname}'");

                    let bytes = B64.decode(exp["bytes_b64"].as_str().unwrap()).unwrap();
                    if format == "pdf" {
                        assert!(bytes.starts_with(b"%PDF-"));
                    } else {
                        let svg_text = std::str::from_utf8(&bytes).unwrap();
                        assert!(svg_text.contains(expected_vb));
                    }
                }
            }
        }

        let _ = std::fs::remove_dir_all(&dir);
    }
}
