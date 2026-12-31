use crate::ingestors::google::ParsedStoreImport;
use crate::language::detect_review_language;
use crate::models::NewReviewInput;
use regex::Regex;
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::time::Duration;

pub const DEFAULT_TRIPADVISOR_API_BASE: &str = "https://api.content.tripadvisor.com/api/v1";
pub const DEFAULT_QUERY_LANGUAGES: &[&str] = &["en", "it", "fr", "de", "es", "pt", "nl"];

/// Extracts a numeric Tripadvisor `locationId` from either a plain numeric string (`"1948273"`)
/// or a full Tripadvisor URL (`"...-g187849-d1948273-Reviews-..."`).
pub fn extract_tripadvisor_location_id(raw: &str) -> Result<String, String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err("Please enter your Tripadvisor Location ID or full Tripadvisor store URL.".to_string());
    }
    if trimmed.chars().all(|c| c.is_ascii_digit()) {
        return Ok(trimmed.to_string());
    }
    let re = Regex::new(r"(?i)-d(\d+)(?:[-/.?]|$)").unwrap();
    if let Some(caps) = re.captures(trimmed) {
        if let Some(m) = caps.get(1) {
            return Ok(m.as_str().to_string());
        }
    }
    Err(format!(
        "Could not extract a numeric Tripadvisor Location ID from '{}'. Paste either the numeric ID (e.g. 1948273) or the full Tripadvisor URL containing '-d1948273-'.",
        trimmed
    ))
}

fn hash_uid(parts: &[&str]) -> String {
    let mut hasher = Sha256::new();
    for p in parts {
        hasher.update(p.as_bytes());
        hasher.update(b"|");
    }
    hex::encode(hasher.finalize())[..24].to_string()
}

pub fn parse_tripadvisor_review_object(item: &Value) -> Option<NewReviewInput> {
    let rating = item
        .get("rating")
        .or_else(|| item.get("bubbles"))
        .or_else(|| item.get("score"))
        .and_then(|v| {
            v.as_f64()
                .or_else(|| v.as_str().and_then(|s| s.trim().parse::<f64>().ok()))
        })?
        .clamp(1.0, 5.0);

    let author = item
        .get("user")
        .and_then(|u| u.get("username").or_else(|| u.get("name")))
        .or_else(|| item.get("author"))
        .or_else(|| item.get("author_name"))
        .or_else(|| item.get("username"))
        .and_then(|v| v.as_str())
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .unwrap_or("Tripadvisor Guest")
        .to_string();

    let title = item
        .get("title")
        .and_then(|v| v.as_str())
        .map(|s| s.trim())
        .filter(|s| !s.is_empty());

    let body_text = item
        .get("text")
        .or_else(|| item.get("review"))
        .or_else(|| item.get("comment"))
        .or_else(|| item.get("content"))
        .and_then(|v| v.as_str())
        .map(|s| s.trim())
        .unwrap_or("");

    let original_text = match (title, body_text.is_empty()) {
        (Some(t), false) => {
            if body_text.starts_with(t) {
                body_text.to_string()
            } else {
                format!("{} — {}", t, body_text)
            }
        }
        (Some(t), true) => t.to_string(),
        (None, _) => body_text.to_string(),
    };

    let published_at = item
        .get("published_date")
        .or_else(|| item.get("published_at"))
        .or_else(|| item.get("date"))
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .trim()
        .to_string();

    let explicit_lang = item
        .get("lang")
        .or_else(|| item.get("language"))
        .and_then(|v| v.as_str());

    let detected_lang = detect_review_language(&original_text, explicit_lang);

    let owner_reply_text = item
        .get("owner_response")
        .and_then(|o| o.get("text").or(Some(o)))
        .or_else(|| item.get("owner_reply"))
        .and_then(|v| v.as_str())
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());

    let owner_reply_at = item
        .get("owner_response")
        .and_then(|o| o.get("published_date"))
        .and_then(|v| v.as_str())
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());

    let external_uid = item
        .get("id")
        .and_then(|v| {
            v.as_i64()
                .map(|n| n.to_string())
                .or_else(|| v.as_str().map(|s| s.trim().to_string()))
        })
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| hash_uid(&[&author, &published_at, &original_text]));

    Some(NewReviewInput {
        external_uid,
        author_name: author,
        rating,
        original_text,
        translated_text: None,
        owner_reply_text,
        owner_reply_at,
        published_at: published_at.clone(),
        raw_time_label: published_at,
        detected_lang,
    })
}

/// Fetches official store details and multi-language reviews from the Tripadvisor Content API v1.
/// Because Tripadvisor's Content API caps each call at 5 reviews per language, iterating across
/// multiple languages (`en`, `it`, `fr`, `de`, `es`, etc.) legitimately gathers up to 5 official
/// reviews per language and deduplicates by review ID.
pub async fn sync_tripadvisor_content_api(
    api_key: &str,
    location_id_or_url: &str,
    languages: Option<&[String]>,
    api_base_override: Option<&str>,
) -> Result<ParsedStoreImport, String> {
    let key = api_key.trim();
    if key.is_empty() {
        return Err("Please enter your Tripadvisor Content API key.".to_string());
    }
    let loc_id = extract_tripadvisor_location_id(location_id_or_url)?;
    let base = api_base_override
        .unwrap_or(DEFAULT_TRIPADVISOR_API_BASE)
        .trim_end_matches('/');

    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(20))
        .build()
        .map_err(|e| format!("HTTP client error: {}", e))?;

    // 1. Fetch Location Details
    let details_url = format!(
        "{}/location/{}/details?key={}&language=en",
        base,
        urlencoding::encode(&loc_id),
        urlencoding::encode(key)
    );
    let details_resp = client
        .get(&details_url)
        .header("Accept", "application/json")
        .send()
        .await
        .map_err(|e| format!("Tripadvisor Details API network error: {}", e))?;

    if !details_resp.status().is_success() {
        let err_body = details_resp.text().await.unwrap_or_default();
        return Err(format!("Tripadvisor Content API error: {}", err_body));
    }
    let details_json: Value = details_resp
        .json()
        .await
        .map_err(|e| format!("Invalid Tripadvisor Details JSON: {}", e))?;

    let store_name = details_json
        .get("name")
        .and_then(|v| v.as_str())
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());

    let overall_rating = details_json
        .get("rating")
        .and_then(|v| {
            v.as_f64()
                .or_else(|| v.as_str().and_then(|s| s.parse::<f64>().ok()))
        })
        .unwrap_or(4.8);

    let total_review_count = details_json
        .get("num_reviews")
        .and_then(|v| {
            v.as_i64()
                .or_else(|| v.as_str().and_then(|s| s.parse::<i64>().ok()))
        })
        .unwrap_or(0);

    let review_qr_url = details_json
        .get("write_review")
        .or_else(|| details_json.get("web_url"))
        .and_then(|v| v.as_str())
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());

    let read_reviews_qr_url = details_json
        .get("web_url")
        .or_else(|| details_json.get("write_review"))
        .and_then(|v| v.as_str())
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());

    let store_subtitle = details_json
        .get("address_obj")
        .and_then(|a| a.get("city"))
        .and_then(|v| v.as_str())
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());

    // 2. Fetch up to 5 official reviews per language
    let langs_to_query: Vec<String> = match languages {
        Some(list) if !list.is_empty() => list.to_vec(),
        _ => DEFAULT_QUERY_LANGUAGES
            .iter()
            .map(|s| s.to_string())
            .collect(),
    };

    let mut deduped: Vec<NewReviewInput> = Vec::new();
    let mut seen_uids = std::collections::HashSet::new();

    for lang in &langs_to_query {
        let rev_url = format!(
            "{}/location/{}/reviews?key={}&language={}",
            base,
            urlencoding::encode(&loc_id),
            urlencoding::encode(key),
            urlencoding::encode(lang.trim())
        );
        let Ok(resp) = client
            .get(&rev_url)
            .header("Accept", "application/json")
            .send()
            .await
        else {
            continue;
        };
        if !resp.status().is_success() {
            continue;
        }
        let Ok(rev_json) = resp.json::<Value>().await else {
            continue;
        };
        if let Some(arr) = rev_json.get("data").and_then(|d| d.as_array()) {
            for obj in arr {
                if let Some(parsed) = parse_tripadvisor_review_object(obj) {
                    if seen_uids.insert(parsed.external_uid.clone()) {
                        deduped.push(parsed);
                    }
                }
            }
        }
    }

    if deduped.is_empty() {
        return Err(
            "Connected to Tripadvisor Location Details, but 0 reviews were returned across the queried languages."
                .to_string(),
        );
    }

    Ok(ParsedStoreImport {
        store_name,
        store_subtitle,
        overall_rating,
        total_review_count: total_review_count.max(deduped.len() as i64),
        review_qr_url,
        read_reviews_qr_url,
        source_label: format!("Tripadvisor Official Content API (Location #{})", loc_id),
        reviews: deduped,
    })
}

/// Parses a read-only JSON or CSV Tripadvisor archive export.
pub fn parse_tripadvisor_export_bytes(
    bytes: &[u8],
    file_name: &str,
) -> Result<ParsedStoreImport, String> {
    let text = std::str::from_utf8(bytes)
        .map_err(|_| "Export file must be UTF-8 encoded JSON or CSV.".to_string())?;
    let trimmed = text.trim();
    let lower_name = file_name.trim().to_lowercase();

    let mut reviews = Vec::new();
    let mut store_name: Option<String> = None;

    if lower_name.ends_with(".json") || trimmed.starts_with('{') || trimmed.starts_with('[') {
        let val: Value = serde_json::from_str(trimmed)
            .map_err(|e| format!("Invalid JSON in '{}': {}", file_name, e))?;
        if let Some(n) = val
            .get("name")
            .or_else(|| val.get("store_name"))
            .and_then(|v| v.as_str())
        {
            if !n.trim().is_empty() {
                store_name = Some(n.trim().to_string());
            }
        }
        let arr_opt = val
            .get("data")
            .or_else(|| val.get("reviews"))
            .and_then(|v| v.as_array())
            .or_else(|| val.as_array());
        if let Some(arr) = arr_opt {
            for item in arr {
                if let Some(r) = parse_tripadvisor_review_object(item) {
                    reviews.push(r);
                }
            }
        }
    } else {
        let mut rdr = csv::ReaderBuilder::new()
            .flexible(true)
            .from_reader(trimmed.as_bytes());
        let headers = rdr
            .headers()
            .map_err(|e| format!("Failed to read CSV headers: {}", e))?
            .iter()
            .map(|h| h.trim().to_lowercase())
            .collect::<Vec<_>>();

        for record_res in rdr.records() {
            let Ok(rec) = record_res else {
                continue;
            };
            let mut row_map = HashMap::new();
            for (idx, h) in headers.iter().enumerate() {
                if let Some(val) = rec.get(idx) {
                    row_map.insert(h.as_str(), val.trim());
                }
            }
            let get_any = |keys: &[&str]| -> Option<String> {
                for k in keys {
                    if let Some(&v) = row_map.get(k) {
                        if !v.is_empty() {
                            return Some(v.to_string());
                        }
                    }
                }
                None
            };

            let Some(rating_str) = get_any(&["rating", "bubbles", "score", "stars"]) else {
                continue;
            };
            let Ok(rating) = rating_str.parse::<f64>() else {
                continue;
            };
            let author =
                get_any(&["author", "author_name", "username", "reviewer", "user"]).unwrap_or_else(|| "Tripadvisor Guest".to_string());
            let title = get_any(&["title", "headline", "summary"]);
            let body = get_any(&["text", "review", "comment", "content", "review_text"]).unwrap_or_default();
            let original_text = match (title, body.is_empty()) {
                (Some(t), false) => format!("{} — {}", t, body),
                (Some(t), true) => t,
                (None, _) => body,
            };
            let published_at = get_any(&["published_date", "published_at", "date", "created_at"]).unwrap_or_default();
            let lang_hint = get_any(&["lang", "language"]);
            let detected_lang = detect_review_language(&original_text, lang_hint.as_deref());
            let owner_reply_text = get_any(&["owner_response", "owner_reply", "response"]);
            let external_uid =
                get_any(&["id", "review_id"]).unwrap_or_else(|| hash_uid(&[&author, &published_at, &original_text]));

            reviews.push(NewReviewInput {
                external_uid,
                author_name: author,
                rating: rating.clamp(1.0, 5.0),
                original_text,
                translated_text: None,
                owner_reply_text,
                owner_reply_at: None,
                published_at: published_at.clone(),
                raw_time_label: published_at,
                detected_lang,
            });
        }
    }

    let mut seen = std::collections::HashSet::new();
    reviews.retain(|r| seen.insert(r.external_uid.clone()));

    if reviews.is_empty() {
        return Err(
            "No valid Tripadvisor reviews were found in this file. Expected JSON or CSV with rating, reviewer/username, date, and review text columns."
                .to_string(),
        );
    }

    let count = reviews.len() as i64;
    let avg = reviews.iter().map(|r| r.rating).sum::<f64>() / (count as f64);

    Ok(ParsedStoreImport {
        store_name,
        store_subtitle: None,
        overall_rating: (avg * 100.0).round() / 100.0,
        total_review_count: count,
        review_qr_url: None,
        read_reviews_qr_url: None,
        source_label: format!("Tripadvisor Archive Import ({})", file_name),
        reviews,
    })
}
