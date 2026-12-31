use crate::database::Database;
use crate::language::{detect_review_language, language_display_name, split_google_translation};
use crate::models::{
    JevQueryBreakdown, JevQueryLevelProb, JevScore, JevTestResult, Platform, Review,
    ReviewWithScore, SelectionFilters,
};
use chrono::{DateTime, Duration as ChronoDuration, NaiveDate, Utc};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::Semaphore;
use tokio::task::JoinSet;

pub const DEFAULT_OPENROUTER_DECISIONS_URL: &str = "https://openrouter.ai/api/alpha/decisions";
pub const DEFAULT_JEV_MODEL: &str = "typesafe/jev-1.14";
const MAX_CONCURRENT_JEV_CALLS: usize = 4;

fn value_as_f64(v: &Value) -> Option<f64> {
    if let Some(f) = v.as_f64() {
        Some(f)
    } else if let Some(b) = v.as_bool() {
        Some(if b { 1.0 } else { 0.0 })
    } else if let Some(s) = v.as_str() {
        s.parse::<f64>().ok()
    } else {
        None
    }
}

/// Parses a 4-level `score` rubric response from TypeSafe Jev (`systemone` wire protocol) into `(normalized_0_1, confidence)`.
pub fn parse_jev_rubric_score(answer: &Value, k: usize) -> (f64, f64) {
    let k_safe = k.max(2);
    if let Some(probs) = answer.get("probabilities").and_then(|p| p.as_array()) {
        if probs.len() == k_safe {
            let mut vals: Vec<f64> = probs
                .iter()
                .map(|p| {
                    value_as_f64(p)
                        .or_else(|| {
                            p.as_object().and_then(|o| {
                                o.get("probability")
                                    .or_else(|| o.get("prob"))
                                    .and_then(value_as_f64)
                            })
                        })
                        .unwrap_or(0.0)
                        .max(0.0)
                })
                .collect();
            let sum: f64 = vals.iter().sum();
            if sum > 0.0 {
                for v in &mut vals {
                    *v /= sum;
                }
                let expected_idx: f64 = vals
                    .iter()
                    .enumerate()
                    .map(|(i, p)| (i as f64) * (*p))
                    .sum();
                let norm = (expected_idx / ((k_safe - 1) as f64)).clamp(0.0, 1.0);
                let conf = answer
                    .get("confidence")
                    .and_then(value_as_f64)
                    .unwrap_or_else(|| vals.iter().copied().fold(0.0f64, f64::max))
                    .clamp(0.0, 1.0);
                return (norm, conf);
            }
        }
    }

    if let Some(raw_score) = answer
        .get("score")
        .or_else(|| answer.get("expected_score"))
        .and_then(value_as_f64)
    {
        let norm = if (1.0..=(k_safe as f64)).contains(&raw_score) {
            (raw_score - 1.0) / ((k_safe - 1) as f64)
        } else {
            raw_score / ((k_safe - 1) as f64)
        };
        let conf = answer
            .get("confidence")
            .and_then(value_as_f64)
            .unwrap_or(0.85)
            .clamp(0.0, 1.0);
        return (norm.clamp(0.0, 1.0), conf);
    }

    (0.5, 0.5)
}

pub fn parse_jev_noul_prob(answer: &Value) -> f64 {
    if let Some(v) = answer.get("noul").and_then(value_as_f64) {
        return v.clamp(0.0, 1.0);
    }
    if let Some(obj) = answer.get("probabilities").and_then(|p| p.as_object()) {
        if let Some(v) = obj
            .get("true")
            .or_else(|| obj.get("yes"))
            .or_else(|| obj.get("True"))
            .and_then(value_as_f64)
        {
            return v.clamp(0.0, 1.0);
        }
    }
    if let Some(v) = answer
        .get("probability")
        .or_else(|| answer.get("value"))
        .and_then(value_as_f64)
    {
        return v.clamp(0.0, 1.0);
    }
    0.0
}

pub fn build_review_jev_questions(specialty_prompt: &str) -> Value {
    let mut map = serde_json::Map::new();

    map.insert(
        "q_clarity".to_string(),
        json!({
            "type": "score",
            "instructions": "Evaluate how well-written, clear, natural, and easy to read at a glance this shop review is (in its original language) for a printed storefront poster.",
            "criteria": [
                "Fragmented, cryptic, noisy, or hard to read on a storefront display",
                "Basic acceptable sentence with minimal polish",
                "Clear, natural, well-phrased review that reads smoothly",
                "Exceptionally well-written, articulate, vivid, and effortless for passers-by to read"
            ]
        }),
    );

    map.insert(
        "q_specificity".to_string(),
        json!({
            "type": "score",
            "instructions": "Rate how much concrete, informative detail this review gives about specific products, food/items, craftsmanship, atmosphere, or customer service.",
            "criteria": [
                "Purely generic praise with zero specifics (e.g. 'Good place', 'Nice')",
                "Mentions one broad aspect (e.g. 'good coffee' or 'friendly staff') without detail",
                "Names specific items, qualities, or service moments that inform new customers",
                "Rich, concrete details about signature offerings, quality, and experience"
            ]
        }),
    );

    map.insert(
        "q_warmth".to_string(),
        json!({
            "type": "score",
            "instructions": "Rate the authentic warmth, genuine customer delight, and persuasive appeal that would make a passer-by want to enter this small business.",
            "criteria": [
                "Lukewarm, neutral, hesitant, or complains prominently",
                "Polite satisfaction without memorable enthusiasm",
                "Warm, genuinely pleased endorsement",
                "Heartfelt, authentic enthusiasm that inspires immediate trust in passers-by"
            ]
        }),
    );

    let clean_spec = specialty_prompt.trim();
    if !clean_spec.is_empty() {
        map.insert(
            "q_specialty".to_string(),
            json!({
                "type": "noul",
                "instructions": format!(
                    "Does this customer review positively mention or highlight the following specialty/aspect: {}?",
                    clean_spec
                ),
                "criteria": {
                    "true": format!("Yes, the review mentions or praises {}.", clean_spec),
                    "false": format!("No, the review does not mention {}.", clean_spec)
                }
            }),
        );
    }

    Value::Object(map)
}

pub async fn evaluate_single_review_with_jev(
    client: &reqwest::Client,
    endpoint_url: &str,
    api_key: &str,
    model: &str,
    review: &Review,
    specialty_prompt: &str,
) -> Result<JevScore, String> {
    let state = json!({
        "platform": review.platform,
        "rating": review.rating,
        "language": review.detected_lang,
        "author": review.author_name,
        "published_at": review.published_at,
        "review_text": review.original_text,
    });

    let questions = build_review_jev_questions(specialty_prompt);
    let payload = json!({
        "model": model,
        "state": state,
        "questions": questions,
    });

    let mut req = client
        .post(endpoint_url)
        .header("Content-Type", "application/json")
        .header("Authorization", format!("Bearer {}", api_key.trim()))
        .json(&payload);

    if endpoint_url.contains("openrouter.ai") {
        req = req
            .header("HTTP-Referer", "https://mybestreviews.local")
            .header("X-Title", "MyBestReviews");
    }

    let resp = req
        .send()
        .await
        .map_err(|e| format!("OpenRouter Jev network error: {}", e))?;

    let status = resp.status();
    let body_text = resp.text().await.unwrap_or_default();
    if !status.is_success() {
        let mut msg = body_text.clone();
        if let Ok(v) = serde_json::from_str::<Value>(&body_text) {
            if let Some(err_str) = v
                .get("error")
                .and_then(|e| e.get("message").or(Some(e)))
                .and_then(|m| m.as_str())
            {
                msg = err_str.to_string();
            }
        }
        return Err(format!(
            "OpenRouter Decisions API error ({}): {}",
            status.as_u16(),
            msg
        ));
    }

    let data: Value = serde_json::from_str(&body_text)
        .map_err(|_| "Invalid JSON returned by OpenRouter Decisions endpoint.".to_string())?;
    let answers = data.get("answers").unwrap_or(&data);

    let (clarity, c1) = answers
        .get("q_clarity")
        .map(|a| parse_jev_rubric_score(a, 4))
        .unwrap_or((0.5, 0.5));
    let (specificity, c2) = answers
        .get("q_specificity")
        .map(|a| parse_jev_rubric_score(a, 4))
        .unwrap_or((0.5, 0.5));
    let (warmth, c3) = answers
        .get("q_warmth")
        .map(|a| parse_jev_rubric_score(a, 4))
        .unwrap_or((0.5, 0.5));

    let clean_spec = specialty_prompt.trim().to_string();
    let specialty_score = if !clean_spec.is_empty() {
        answers.get("q_specialty").map(parse_jev_noul_prob)
    } else {
        None
    };

    Ok(JevScore {
        review_id: review.id,
        model_used: model.to_string(),
        clarity_score: (clarity * 10000.0).round() / 10000.0,
        specificity_score: (specificity * 10000.0).round() / 10000.0,
        warmth_score: (warmth * 10000.0).round() / 10000.0,
        confidence: (((c1 + c2 + c3) / 3.0) * 10000.0).round() / 10000.0,
        specialty_prompt: clean_spec,
        specialty_score: specialty_score.map(|s| (s * 10000.0).round() / 10000.0),
        scored_at: Utc::now().to_rfc3339(),
    })
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct BatchScoreReport {
    pub evaluated_count: usize,
    pub cached_skipped_count: usize,
    pub model_used: String,
}

/// Evaluates unscored (or specialty-changed) reviews for the active store mode using TypeSafe Jev
/// and persists scores in SQLite so future preset switches happen offline in 0 ms.
/// When `languages_filter` is non-empty, only reviews matching those ISO language codes are scored.
#[allow(clippy::too_many_arguments)]
pub async fn score_reviews_for_platform(
    db: &Database,
    platform: Platform,
    api_key: &str,
    model: &str,
    specialty_prompt: &str,
    languages_filter: Option<&[String]>,
    endpoint_override: Option<&str>,
    force_rescore: bool,
) -> Result<BatchScoreReport, String> {
    if api_key.trim().is_empty() {
        return Err(
            "AI ranking requires an activation code or OpenRouter API key. Click 'AI Assist (Optional)' in the top bar to activate."
                .to_string(),
        );
    }

    let endpoint = endpoint_override
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .unwrap_or(DEFAULT_OPENROUTER_DECISIONS_URL)
        .to_string();
    let active_model = if model.trim().is_empty() {
        DEFAULT_JEV_MODEL.to_string()
    } else {
        model.trim().to_string()
    };
    let clean_spec = specialty_prompt.trim().to_string();
    let active_langs: Vec<String> = languages_filter
        .unwrap_or(&[])
        .iter()
        .map(|s| s.trim().to_lowercase())
        .filter(|s| !s.is_empty())
        .collect();

    let items = db.list_reviews_for_active_mode(platform)?;
    let mut to_evaluate = Vec::new();
    let mut skipped = 0usize;

    for item in items {
        if item.review.word_count < 2 {
            skipped += 1;
            continue;
        }
        if !active_langs.is_empty()
            && !active_langs
                .iter()
                .any(|l| l.eq_ignore_ascii_case(&item.review.detected_lang))
        {
            skipped += 1;
            continue;
        }
        let needs_eval = match &item.jev {
            None => true,
            Some(existing) => {
                force_rescore
                    || existing.model_used.ends_with("(demo)")
                    || (!clean_spec.is_empty() && existing.specialty_prompt != clean_spec)
            }
        };
        if needs_eval {
            to_evaluate.push(item.review);
        } else {
            skipped += 1;
        }
    }

    if to_evaluate.is_empty() {
        return Ok(BatchScoreReport {
            evaluated_count: 0,
            cached_skipped_count: skipped,
            model_used: active_model,
        });
    }

    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(30))
        .build()
        .map_err(|e| format!("Failed to initialize HTTP client: {}", e))?;

    let sem = Arc::new(Semaphore::new(MAX_CONCURRENT_JEV_CALLS));
    let mut join_set = JoinSet::new();
    let api_key_owned = api_key.trim().to_string();

    for rev in to_evaluate {
        let permit_sem = Arc::clone(&sem);
        let c = client.clone();
        let ep = endpoint.clone();
        let k = api_key_owned.clone();
        let m = active_model.clone();
        let sp = clean_spec.clone();

        join_set.spawn(async move {
            let _permit = permit_sem.acquire().await.map_err(|e| e.to_string())?;
            evaluate_single_review_with_jev(&c, &ep, &k, &m, &rev, &sp).await
        });
    }

    let mut evaluated = 0usize;
    let mut first_err: Option<String> = None;

    while let Some(res) = join_set.join_next().await {
        match res {
            Ok(Ok(score)) => {
                db.upsert_jev_score(&score)?;
                evaluated += 1;
            }
            Ok(Err(e)) => {
                if first_err.is_none() {
                    first_err = Some(e);
                }
            }
            Err(join_err) => {
                if first_err.is_none() {
                    first_err = Some(format!("Scoring task error: {}", join_err));
                }
            }
        }
    }

    if evaluated == 0 {
        if let Some(err) = first_err {
            return Err(err);
        }
    }

    Ok(BatchScoreReport {
        evaluated_count: evaluated,
        cached_skipped_count: skipped,
        model_used: active_model,
    })
}

/// Computes the instant [0.0, 100.0] ranking score for a review under the chosen shop-owner preset.
pub fn compute_composite_score(
    review: &Review,
    jev: Option<&JevScore>,
    ranking_preset: &str,
    specialty_prompt: &str,
) -> Option<f64> {
    let j = jev?;
    let rating_factor = ((review.rating - 1.0) / 4.0).clamp(0.0, 1.0);
    let wc = review.word_count as f64;

    let mut base = match ranking_preset {
        "short_punchy" => {
            // Ideal poster card length: ~12..40 words
            let length_bonus = if (10.0..=42.0).contains(&wc) {
                1.0
            } else if wc < 10.0 {
                (wc / 10.0).clamp(0.25, 1.0)
            } else {
                (1.0 - ((wc - 42.0) / 110.0)).clamp(0.45, 1.0)
            };
            (0.40 * j.clarity_score + 0.30 * j.specificity_score + 0.30 * j.warmth_score)
                * (0.72 + 0.28 * length_bonus)
        }
        "detailed_stories" => {
            let depth_bonus = if wc >= 28.0 {
                1.0
            } else {
                (wc / 28.0).clamp(0.30, 1.0)
            };
            (0.28 * j.clarity_score + 0.47 * j.specificity_score + 0.25 * j.warmth_score)
                * (0.72 + 0.28 * depth_bonus)
        }
        _ => {
            // "best_overall"
            0.35 * j.clarity_score + 0.40 * j.specificity_score + 0.25 * j.warmth_score
        }
    };

    // Slight tie-breaker preference for higher star/bubble ratings
    base = 0.88 * base + 0.12 * rating_factor;

    let clean_spec = specialty_prompt.trim();
    if !clean_spec.is_empty() && j.specialty_prompt == clean_spec {
        if let Some(sp_prob) = j.specialty_score {
            base = 0.78 * base + 0.22 * sp_prob;
        }
    }

    Some((base * 1000.0).round() / 10.0) // 0.0 .. 100.0
}

fn parse_review_date_utc(iso_or_date: &str) -> Option<DateTime<Utc>> {
    if let Ok(dt) = DateTime::parse_from_rfc3339(iso_or_date.trim()) {
        return Some(dt.with_timezone(&Utc));
    }
    if let Ok(nd) = NaiveDate::parse_from_str(iso_or_date.trim().get(0..10).unwrap_or(""), "%Y-%m-%d") {
        return nd
            .and_hms_opt(12, 0, 0)
            .map(|ndt| DateTime::<Utc>::from_naive_utc_and_offset(ndt, Utc));
    }
    None
}

pub fn filter_and_rank_reviews(
    items: Vec<ReviewWithScore>,
    filters: &SelectionFilters,
) -> Vec<ReviewWithScore> {
    let now = Utc::now();
    let cutoff_after: Option<DateTime<Utc>> = match filters.date_preset.as_str() {
        "30d" => Some(now - ChronoDuration::days(30)),
        "6m" => Some(now - ChronoDuration::days(183)),
        "12m" => Some(now - ChronoDuration::days(365)),
        "custom" => filters
            .date_from
            .as_deref()
            .and_then(parse_review_date_utc),
        _ => None,
    };
    let cutoff_before: Option<DateTime<Utc>> = if filters.date_preset == "custom" {
        filters
            .date_to
            .as_deref()
            .and_then(parse_review_date_utc)
            .map(|dt| dt + ChronoDuration::days(1))
    } else {
        None
    };

    let normalized_langs: Vec<String> = filters
        .languages
        .iter()
        .map(|l| l.trim().to_ascii_lowercase())
        .filter(|l| !l.is_empty())
        .collect();
    let has_lang_filter = !normalized_langs.is_empty();
    let has_date_filter = cutoff_after.is_some() || cutoff_before.is_some();

    let mut out: Vec<ReviewWithScore> = items
        .into_iter()
        .filter(|item| {
            let r = &item.review;
            if filters.hide_empty_text && r.original_text.trim().is_empty() {
                return false;
            }
            if r.rating + 1e-6 < filters.min_rating {
                return false;
            }
            if has_lang_filter
                && !normalized_langs
                    .iter()
                    .any(|l| l.eq_ignore_ascii_case(&r.detected_lang))
            {
                return false;
            }
            if has_date_filter {
                if let Some(dt) = parse_review_date_utc(&r.published_at) {
                    if let Some(after) = cutoff_after {
                        if dt < after {
                            return false;
                        }
                    }
                    if let Some(before) = cutoff_before {
                        if dt > before {
                            return false;
                        }
                    }
                }
            }
            true
        })
        .map(|mut item| {
            item.composite_score = compute_composite_score(
                &item.review,
                item.jev.as_ref(),
                &filters.ranking_preset,
                &filters.specialty_prompt,
            );
            item
        })
        .collect();

    if filters.ranking_preset == "most_recent" {
        out.sort_by(|a, b| {
            b.review
                .published_at
                .cmp(&a.review.published_at)
                .then_with(|| b.review.id.cmp(&a.review.id))
        });
    } else if filters.ranking_preset == "highest_rated" {
        out.sort_by(|a, b| {
            b.review
                .rating
                .partial_cmp(&a.review.rating)
                .unwrap_or(std::cmp::Ordering::Equal)
                .then_with(|| b.review.published_at.cmp(&a.review.published_at))
                .then_with(|| b.review.id.cmp(&a.review.id))
        });
    } else {
        out.sort_by(|a, b| {
            let sa = a.composite_score.unwrap_or(-1.0);
            let sb = b.composite_score.unwrap_or(-1.0);
            sb.partial_cmp(&sa)
                .unwrap_or(std::cmp::Ordering::Equal)
                .then_with(|| {
                    b.review
                        .rating
                        .partial_cmp(&a.review.rating)
                        .unwrap_or(std::cmp::Ordering::Equal)
                })
                .then_with(|| b.review.published_at.cmp(&a.review.published_at))
        });
    }

    // Compute per-language rank (#1 of N in English, #1 of M in Italiano, etc.)
    let mut totals_by_lang: HashMap<String, usize> = HashMap::new();
    for item in &out {
        *totals_by_lang
            .entry(item.review.detected_lang.clone())
            .or_insert(0) += 1;
    }
    let mut seen_by_lang: HashMap<String, usize> = HashMap::new();
    for item in &mut out {
        let lang = item.review.detected_lang.clone();
        let rank_entry = seen_by_lang.entry(lang.clone()).or_insert(0);
        *rank_entry += 1;
        item.lang_rank = Some(*rank_entry);
        item.lang_total = totals_by_lang.get(&lang).copied();
    }

    out
}

fn extract_rubric_level_probs(answer: &Value, criteria_labels: &[String]) -> Vec<JevQueryLevelProb> {
    let k = criteria_labels.len().max(2);
    let mut probs: Vec<f64> = Vec::new();
    if let Some(arr) = answer.get("probabilities").and_then(|p| p.as_array()) {
        if arr.len() == k {
            probs = arr
                .iter()
                .map(|p| {
                    value_as_f64(p)
                        .or_else(|| {
                            p.as_object().and_then(|o| {
                                o.get("probability")
                                    .or_else(|| o.get("prob"))
                                    .and_then(value_as_f64)
                            })
                        })
                        .unwrap_or(0.0)
                        .max(0.0)
                })
                .collect();
        }
    }
    let sum: f64 = probs.iter().sum();
    if probs.len() == k && sum > 0.0 {
        for p in &mut probs {
            *p /= sum;
        }
    } else {
        let (norm, _) = parse_jev_rubric_score(answer, k);
        let approx_idx = (norm * ((k - 1) as f64)).round() as usize;
        probs = (0..k)
            .map(|i| if i == approx_idx.min(k - 1) { 1.0 } else { 0.0 })
            .collect();
    }

    criteria_labels
        .iter()
        .enumerate()
        .map(|(i, lbl)| JevQueryLevelProb {
            label: lbl.clone(),
            probability: (probs.get(i).copied().unwrap_or(0.0) * 10000.0).round() / 10000.0,
        })
        .collect()
}

/// Stateless testing environment helper: runs offline Google-translation splitting + language detection
/// immediately, and when `run_live_jev` is true calls OpenRouter `typesafe/jev-1.14` once and returns
/// full per-query rubric breakdowns, preset scores, and raw request/response JSON without touching SQLite.
#[allow(clippy::too_many_arguments)]
pub async fn test_review_text_with_jev(
    raw_text: &str,
    platform: Platform,
    rating: f64,
    author_name: &str,
    explicit_lang_hint: Option<&str>,
    specialty_prompt: &str,
    run_live_jev: bool,
    api_key: Option<&str>,
    model: &str,
    endpoint_override: Option<&str>,
) -> Result<JevTestResult, String> {
    let (original_text, translated_text) = split_google_translation(raw_text);
    let detected_lang = detect_review_language(&original_text, explicit_lang_hint);
    let detected_lang_name = language_display_name(&detected_lang).to_string();
    let word_count = original_text.split_whitespace().count();
    let char_count = original_text.chars().count();
    let clamped_rating = rating.clamp(1.0, 5.0);

    if !run_live_jev {
        return Ok(JevTestResult {
            original_text,
            translated_text,
            detected_lang,
            detected_lang_name,
            word_count,
            char_count,
            rating: clamped_rating,
            live_jev_ran: false,
            model_used: None,
            queries: Vec::new(),
            preset_scores: None,
            request_payload: None,
            raw_response: None,
        });
    }

    let key = api_key
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .ok_or_else(|| {
            "Enter an Activation Code or personal OpenRouter API key in 'AI Assist (Optional)' to run live Jev queries."
                .to_string()
        })?;

    if original_text.trim().is_empty() {
        return Err("Enter or pick a non-empty review text to test Jev queries.".to_string());
    }

    let endpoint = endpoint_override
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .unwrap_or(DEFAULT_OPENROUTER_DECISIONS_URL);
    let active_model = if model.trim().is_empty() {
        DEFAULT_JEV_MODEL
    } else {
        model.trim()
    };
    let clean_spec = specialty_prompt.trim();

    let state_json = json!({
        "platform": platform.as_str(),
        "rating": clamped_rating,
        "language": detected_lang,
        "author": if author_name.trim().is_empty() { "Test Reviewer" } else { author_name.trim() },
        "published_at": Utc::now().to_rfc3339(),
        "review_text": original_text,
    });
    let questions = build_review_jev_questions(clean_spec);
    let payload = json!({
        "model": active_model,
        "state": state_json,
        "questions": questions,
    });

    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(30))
        .build()
        .map_err(|e| format!("Failed to initialize HTTP client: {}", e))?;

    let mut req = client
        .post(endpoint)
        .header("Content-Type", "application/json")
        .header("Authorization", format!("Bearer {}", key))
        .json(&payload);

    if endpoint.contains("openrouter.ai") {
        req = req
            .header("HTTP-Referer", "https://mybestreviews.local")
            .header("X-Title", "MyBestReviews");
    }

    let resp = req
        .send()
        .await
        .map_err(|e| format!("OpenRouter Jev network error: {}", e))?;
    let status = resp.status();
    let body_text = resp.text().await.unwrap_or_default();
    if !status.is_success() {
        let mut msg = body_text.clone();
        if let Ok(v) = serde_json::from_str::<Value>(&body_text) {
            if let Some(err_str) = v
                .get("error")
                .and_then(|e| e.get("message").or(Some(e)))
                .and_then(|m| m.as_str())
            {
                msg = err_str.to_string();
            }
        }
        return Err(format!(
            "OpenRouter Decisions API error ({}): {}",
            status.as_u16(),
            msg
        ));
    }

    let raw_response: Value = serde_json::from_str(&body_text)
        .map_err(|_| "Invalid JSON returned by OpenRouter Decisions endpoint.".to_string())?;
    let answers = raw_response.get("answers").unwrap_or(&raw_response);

    let mut breakdowns = Vec::new();
    let score_defs = [
        ("q_clarity", "Clarity & Readability"),
        ("q_specificity", "Specificity & Concrete Detail"),
        ("q_warmth", "Warmth & Storefront Appeal"),
    ];

    let mut clarity_norm = 0.5f64;
    let mut specificity_norm = 0.5f64;
    let mut warmth_norm = 0.5f64;

    for (qkey, qtitle) in score_defs {
        let qspec = &questions[qkey];
        let instr = qspec["instructions"].as_str().unwrap_or("").to_string();
        let crit_labels: Vec<String> = qspec["criteria"]
            .as_array()
            .map(|a| {
                a.iter()
                    .filter_map(|v| v.as_str().map(|s| s.to_string()))
                    .collect()
            })
            .unwrap_or_default();
        let ans = answers.get(qkey).cloned().unwrap_or_else(|| json!({}));
        let (norm, conf) = parse_jev_rubric_score(&ans, crit_labels.len().max(2));
        let levels = extract_rubric_level_probs(&ans, &crit_labels);
        let winning_label = levels
            .iter()
            .max_by(|a, b| {
                a.probability
                    .partial_cmp(&b.probability)
                    .unwrap_or(std::cmp::Ordering::Equal)
            })
            .map(|l| l.label.clone())
            .unwrap_or_default();

        match qkey {
            "q_clarity" => clarity_norm = norm,
            "q_specificity" => specificity_norm = norm,
            "q_warmth" => warmth_norm = norm,
            _ => {}
        }

        breakdowns.push(JevQueryBreakdown {
            key: qkey.to_string(),
            title: qtitle.to_string(),
            query_type: "score".to_string(),
            instructions: instr,
            normalized_score: (norm * 10000.0).round() / 10000.0,
            confidence: (conf * 10000.0).round() / 10000.0,
            winning_label,
            levels,
        });
    }

    let mut specialty_score_opt = None;
    if !clean_spec.is_empty() {
        let qspec = &questions["q_specialty"];
        let instr = qspec["instructions"].as_str().unwrap_or("").to_string();
        let ans = answers
            .get("q_specialty")
            .cloned()
            .unwrap_or_else(|| json!({}));
        let prob_yes = parse_jev_noul_prob(&ans);
        let prob_no = (1.0 - prob_yes).clamp(0.0, 1.0);
        let conf = ans
            .get("confidence")
            .and_then(value_as_f64)
            .unwrap_or_else(|| prob_yes.max(prob_no))
            .clamp(0.0, 1.0);
        specialty_score_opt = Some(prob_yes);

        breakdowns.push(JevQueryBreakdown {
            key: "q_specialty".to_string(),
            title: format!("Specialty Boost: \"{}\"", clean_spec),
            query_type: "noul".to_string(),
            instructions: instr,
            normalized_score: (prob_yes * 10000.0).round() / 10000.0,
            confidence: (conf * 10000.0).round() / 10000.0,
            winning_label: if prob_yes >= 0.5 {
                "Yes — Mentions specialty".to_string()
            } else {
                "No — Does not mention specialty".to_string()
            },
            levels: vec![
                JevQueryLevelProb {
                    label: "No".to_string(),
                    probability: (prob_no * 10000.0).round() / 10000.0,
                },
                JevQueryLevelProb {
                    label: "Yes".to_string(),
                    probability: (prob_yes * 10000.0).round() / 10000.0,
                },
            ],
        });
    }

    let synthetic_review = Review {
        id: 0,
        platform: platform.as_str().to_string(),
        is_demo: false,
        external_uid: "test".to_string(),
        author_name: author_name.to_string(),
        rating: clamped_rating,
        original_text: original_text.clone(),
        translated_text: translated_text.clone(),
        owner_reply_text: None,
        owner_reply_at: None,
        published_at: Utc::now().to_rfc3339(),
        raw_time_label: String::new(),
        detected_lang: detected_lang.clone(),
        lang_overridden: false,
        word_count,
        char_count,
        captured_at: Utc::now().to_rfc3339(),
    };
    let synthetic_jev = JevScore {
        review_id: 0,
        model_used: active_model.to_string(),
        clarity_score: clarity_norm,
        specificity_score: specificity_norm,
        warmth_score: warmth_norm,
        confidence: 0.9,
        specialty_prompt: clean_spec.to_string(),
        specialty_score: specialty_score_opt,
        scored_at: Utc::now().to_rfc3339(),
    };

    let preset_scores = json!({
        "best_overall": compute_composite_score(&synthetic_review, Some(&synthetic_jev), "best_overall", clean_spec),
        "short_punchy": compute_composite_score(&synthetic_review, Some(&synthetic_jev), "short_punchy", clean_spec),
        "detailed_stories": compute_composite_score(&synthetic_review, Some(&synthetic_jev), "detailed_stories", clean_spec),
    });

    Ok(JevTestResult {
        original_text,
        translated_text,
        detected_lang,
        detected_lang_name,
        word_count,
        char_count,
        rating: clamped_rating,
        live_jev_ran: true,
        model_used: Some(active_model.to_string()),
        queries: breakdowns,
        preset_scores: Some(preset_scores),
        request_payload: Some(payload),
        raw_response: Some(raw_response),
    })
}
