use crate::language::{detect_review_language, split_google_translation};
use crate::models::NewReviewInput;
use serde::Serialize;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::io::{Cursor, Read};
use std::time::Duration;
use tokio::io::{AsyncReadExt, AsyncWriteExt};

#[derive(Debug, Clone, Serialize)]
pub struct ParsedStoreImport {
    pub store_name: Option<String>,
    pub store_subtitle: Option<String>,
    pub overall_rating: f64,
    pub total_review_count: i64,
    pub review_qr_url: Option<String>,
    pub read_reviews_qr_url: Option<String>,
    pub source_label: String,
    pub reviews: Vec<NewReviewInput>,
}

fn parse_google_star_rating(val: &Value) -> Option<f64> {
    if let Some(n) = val.as_f64() {
        return Some(n.clamp(1.0, 5.0));
    }
    if let Some(s) = val.as_str() {
        return match s.trim().to_uppercase().as_str() {
            "FIVE" | "STAR_RATING_FIVE" | "5" => Some(5.0),
            "FOUR" | "STAR_RATING_FOUR" | "4" => Some(4.0),
            "THREE" | "STAR_RATING_THREE" | "3" => Some(3.0),
            "TWO" | "STAR_RATING_TWO" | "2" => Some(2.0),
            "ONE" | "STAR_RATING_ONE" | "1" => Some(1.0),
            other => other.parse::<f64>().ok().map(|v| v.clamp(1.0, 5.0)),
        };
    }
    None
}

fn hash_uid(parts: &[&str]) -> String {
    let mut hasher = Sha256::new();
    for p in parts {
        hasher.update(p.as_bytes());
        hasher.update(b"|");
    }
    hex::encode(hasher.finalize())[..24].to_string()
}

pub fn parse_google_reviews_json_value(data: &Value) -> Vec<NewReviewInput> {
    let arr_opt = data
        .get("reviews")
        .and_then(|v| v.as_array())
        .or_else(|| data.as_array());

    let Some(arr) = arr_opt else {
        return Vec::new();
    };

    let mut out = Vec::with_capacity(arr.len());
    for item in arr {
        let Some(rating) = item
            .get("starRating")
            .or_else(|| item.get("rating"))
            .and_then(parse_google_star_rating)
        else {
            continue;
        };

        let author = item
            .get("reviewer")
            .and_then(|r| r.get("displayName").or_else(|| r.get("name")))
            .or_else(|| item.get("author_name"))
            .or_else(|| item.get("authorName"))
            .and_then(|v| v.as_str())
            .map(|s| s.trim())
            .filter(|s| !s.is_empty())
            .unwrap_or("Google Reviewer")
            .to_string();

        let raw_comment = item
            .get("comment")
            .or_else(|| item.get("text"))
            .and_then(|v| {
                if let Some(s) = v.as_str() {
                    Some(s.to_string())
                } else {
                    v.get("text").and_then(|t| t.as_str()).map(|s| s.to_string())
                }
            })
            .unwrap_or_default();

        let (original_text, translated_text) = split_google_translation(&raw_comment);

        let published_at = item
            .get("createTime")
            .or_else(|| item.get("updateTime"))
            .or_else(|| item.get("publishTime"))
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .trim()
            .to_string();

        let raw_time_label = item
            .get("relativePublishTimeDescription")
            .and_then(|v| v.as_str())
            .unwrap_or(&published_at)
            .to_string();

        let owner_reply_text = item
            .get("reviewReply")
            .and_then(|rep| rep.get("comment"))
            .and_then(|v| v.as_str())
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty());

        let owner_reply_at = item
            .get("reviewReply")
            .and_then(|rep| rep.get("updateTime"))
            .and_then(|v| v.as_str())
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty());

        let explicit_lang = item
            .get("originalText")
            .and_then(|o| o.get("languageCode"))
            .or_else(|| item.get("languageCode"))
            .and_then(|v| v.as_str());

        let detected_lang = detect_review_language(&original_text, explicit_lang);

        let external_uid = item
            .get("reviewId")
            .or_else(|| item.get("name"))
            .and_then(|v| v.as_str())
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| hash_uid(&[&author, &published_at, &original_text]));

        out.push(NewReviewInput {
            external_uid,
            author_name: author,
            rating,
            original_text,
            translated_text,
            owner_reply_text,
            owner_reply_at,
            published_at,
            raw_time_label,
            detected_lang,
        });
    }

    out
}

/// Parses either a raw Google Takeout `.zip` archive (containing `Google Business Profile/.../reviews.json`
/// and optional `data.json`/`location.json`) OR an extracted `reviews.json` file.
pub fn parse_google_takeout_bytes(bytes: &[u8], file_name: &str) -> Result<ParsedStoreImport, String> {
    let lower_name = file_name.trim().to_lowercase();
    let is_zip = lower_name.ends_with(".zip") || (bytes.len() >= 4 && &bytes[0..4] == b"PK\x03\x04");

    let mut all_reviews = Vec::new();
    let mut detected_store_name: Option<String> = None;
    let mut detected_subtitle: Option<String> = None;
    let mut detected_qr_url: Option<String> = None;
    let mut detected_read_qr_url: Option<String> = None;

    if is_zip {
        let reader = Cursor::new(bytes);
        let mut archive = zip::ZipArchive::new(reader)
            .map_err(|e| format!("Invalid ZIP archive '{}': {}", file_name, e))?;

        for i in 0..archive.len() {
            let mut entry = archive
                .by_index(i)
                .map_err(|e| format!("Failed reading ZIP entry #{}: {}", i, e))?;
            if entry.is_dir() {
                continue;
            }
            let entry_name = entry.name().to_string();
            let entry_lower = entry_name.to_lowercase();
            if !entry_lower.ends_with(".json") {
                continue;
            }

            let mut content = String::new();
            if entry.read_to_string(&mut content).is_err() {
                continue;
            }
            let Ok(json_val) = serde_json::from_str::<Value>(&content) else {
                continue;
            };

            if entry_lower.contains("review") {
                let mut parsed = parse_google_reviews_json_value(&json_val);
                all_reviews.append(&mut parsed);

                // Infer location folder name from Takeout path `.../Locations/<Shop Folder>/reviews.json`
                if detected_store_name.is_none() {
                    let segments: Vec<&str> = entry_name.split('/').collect();
                    if segments.len() >= 2 {
                        let parent_folder = segments[segments.len() - 2].trim();
                        if !parent_folder.is_empty()
                            && !parent_folder.eq_ignore_ascii_case("locations")
                            && !parent_folder.eq_ignore_ascii_case("google business profile")
                        {
                            detected_store_name = Some(parent_folder.to_string());
                        }
                    }
                }
            } else if entry_lower.ends_with("data.json") || entry_lower.ends_with("location.json") {
                if let Some(title) = json_val
                    .get("title")
                    .or_else(|| json_val.get("locationName"))
                    .and_then(|v| v.as_str())
                {
                    if !title.trim().is_empty() {
                        detected_store_name = Some(title.trim().to_string());
                    }
                }
                if let Some(uri) = json_val
                    .get("metadata")
                    .and_then(|m| m.get("newReviewUri").or_else(|| m.get("mapsUri")))
                    .and_then(|v| v.as_str())
                {
                    if !uri.trim().is_empty() {
                        detected_qr_url = Some(uri.trim().to_string());
                    }
                }
                if let Some(uri) = json_val
                    .get("metadata")
                    .and_then(|m| m.get("mapsUri").or_else(|| m.get("newReviewUri")))
                    .and_then(|v| v.as_str())
                {
                    if !uri.trim().is_empty() {
                        detected_read_qr_url = Some(uri.trim().to_string());
                    }
                }
                if let Some(cat) = json_val
                    .get("categories")
                    .and_then(|c| c.get("primaryCategory"))
                    .and_then(|p| p.get("displayName"))
                    .and_then(|v| v.as_str())
                {
                    if !cat.trim().is_empty() {
                        detected_subtitle = Some(cat.trim().to_string());
                    }
                }
            }
        }
    } else {
        let content = std::str::from_utf8(bytes)
            .map_err(|_| "File is not valid UTF-8 JSON or a Google Takeout .zip archive.".to_string())?;
        let json_val: Value = serde_json::from_str(content)
            .map_err(|e| format!("Invalid JSON in '{}': {}", file_name, e))?;
        all_reviews = parse_google_reviews_json_value(&json_val);

        if let Some(title) = json_val
            .get("title")
            .or_else(|| json_val.get("storeName"))
            .and_then(|v| v.as_str())
        {
            if !title.trim().is_empty() {
                detected_store_name = Some(title.trim().to_string());
            }
        }
    }

    // Deduplicate by external_uid
    let mut seen = std::collections::HashSet::new();
    all_reviews.retain(|r| seen.insert(r.external_uid.clone()));

    if all_reviews.is_empty() {
        return Err(
            "No Google Business reviews were found in this file. Make sure you exported 'Google Business Profile' from takeout.google.com (either the .zip archive or reviews.json)."
                .to_string(),
        );
    }

    let total_count = all_reviews.len() as i64;
    let sum_ratings: f64 = all_reviews.iter().map(|r| r.rating).sum();
    let avg_rating = sum_ratings / (total_count as f64);

    Ok(ParsedStoreImport {
        store_name: detected_store_name,
        store_subtitle: detected_subtitle,
        overall_rating: (avg_rating * 100.0).round() / 100.0,
        total_review_count: total_count,
        review_qr_url: detected_qr_url,
        read_reviews_qr_url: detected_read_qr_url,
        source_label: format!("Google Takeout Official Export ({})", file_name),
        reviews: all_reviews,
    })
}

/// Paginates `accounts.locations.reviews.list` using a Google Business Profile OAuth 2.0 Bearer token.
/// Automatically discovers `{accountId}` and `{locationId}` when `location_resource_path` is omitted.
pub async fn sync_google_business_with_token(
    access_token: &str,
    location_resource_override: Option<&str>,
    accounts_api_base: Option<&str>,
    mybusiness_v4_base: Option<&str>,
) -> Result<ParsedStoreImport, String> {
    let token = access_token.trim();
    if token.is_empty() {
        return Err("Google Business OAuth access token is empty.".to_string());
    }

    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(25))
        .build()
        .map_err(|e| format!("HTTP client init failed: {}", e))?;

    let acc_base = accounts_api_base
        .unwrap_or("https://mybusinessaccountmanagement.googleapis.com/v1")
        .trim_end_matches('/');
    let biz_info_base = accounts_api_base
        .unwrap_or("https://mybusinessbusinessinformation.googleapis.com/v1")
        .trim_end_matches('/');
    let v4_base = mybusiness_v4_base
        .unwrap_or("https://mybusiness.googleapis.com/v4")
        .trim_end_matches('/');

    let mut store_name: Option<String> = None;
    let mut store_qr_url: Option<String> = None;
    let mut store_read_qr_url: Option<String> = None;

    let location_path = if let Some(ov) = location_resource_override
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
    {
        ov.trim_start_matches('/').to_string()
    } else {
        // 1. Discover first account
        let acc_resp = client
            .get(format!("{}/accounts", acc_base))
            .bearer_auth(token)
            .send()
            .await
            .map_err(|e| format!("Failed to reach Google Business Accounts API: {}", e))?;
        if !acc_resp.status().is_success() {
            let body = acc_resp.text().await.unwrap_or_default();
            return Err(format!(
                "Google Business Accounts API error (have you received Business Profile API quota approval from Google?): {}",
                body
            ));
        }
        let acc_json: Value = acc_resp
            .json()
            .await
            .map_err(|e| format!("Invalid Accounts JSON: {}", e))?;
        let account_name = acc_json
            .get("accounts")
            .and_then(|a| a.as_array())
            .and_then(|a| a.first())
            .and_then(|first| first.get("name"))
            .and_then(|v| v.as_str())
            .ok_or_else(|| "No Google Business Profile accounts found on this Google account.".to_string())?;

        // 2. Discover first location under that account
        let loc_url = format!(
            "{}/{}/locations?readMask=name,title,metadata",
            biz_info_base, account_name
        );
        let loc_resp = client
            .get(&loc_url)
            .bearer_auth(token)
            .send()
            .await
            .map_err(|e| format!("Failed to reach Google Business Information API: {}", e))?;
        if !loc_resp.status().is_success() {
            let body = loc_resp.text().await.unwrap_or_default();
            return Err(format!("Google Business Locations API error: {}", body));
        }
        let loc_json: Value = loc_resp
            .json()
            .await
            .map_err(|e| format!("Invalid Locations JSON: {}", e))?;
        let first_loc = loc_json
            .get("locations")
            .and_then(|l| l.as_array())
            .and_then(|l| l.first())
            .ok_or_else(|| "No verified store locations found under this Google Business account.".to_string())?;

        store_name = first_loc
            .get("title")
            .and_then(|v| v.as_str())
            .map(|s| s.to_string());
        store_qr_url = first_loc
            .get("metadata")
            .and_then(|m| m.get("newReviewUri").or_else(|| m.get("mapsUri")))
            .and_then(|v| v.as_str())
            .map(|s| s.to_string());
        store_read_qr_url = first_loc
            .get("metadata")
            .and_then(|m| m.get("mapsUri").or_else(|| m.get("newReviewUri")))
            .and_then(|v| v.as_str())
            .map(|s| s.to_string());

        let loc_part = first_loc
            .get("name")
            .and_then(|v| v.as_str())
            .ok_or_else(|| "Missing location resource name.".to_string())?;

        if loc_part.starts_with("accounts/") {
            loc_part.to_string()
        } else {
            format!("{}/{}", account_name, loc_part)
        }
    };

    // 3. Paginate v4/{account}/locations/{location}/reviews
    let mut all_reviews = Vec::new();
    let mut next_page_token: Option<String> = None;
    let mut reported_avg: Option<f64> = None;
    let mut reported_total: Option<i64> = None;

    for _page in 0..40 {
        let mut url = format!("{}/{}/reviews?pageSize=50", v4_base, location_path);
        if let Some(ref pt) = next_page_token {
            url.push_str(&format!("&pageToken={}", urlencoding::encode(pt)));
        }
        let resp = client
            .get(&url)
            .bearer_auth(token)
            .send()
            .await
            .map_err(|e| format!("Google Reviews API request failed: {}", e))?;
        if !resp.status().is_success() {
            let body = resp.text().await.unwrap_or_default();
            return Err(format!("Google Business Reviews API error: {}", body));
        }
        let page_json: Value = resp
            .json()
            .await
            .map_err(|e| format!("Invalid Google Reviews JSON: {}", e))?;

        if reported_avg.is_none() {
            reported_avg = page_json.get("averageRating").and_then(|v| v.as_f64());
        }
        if reported_total.is_none() {
            reported_total = page_json.get("totalReviewCount").and_then(|v| v.as_i64());
        }

        let mut batch = parse_google_reviews_json_value(&page_json);
        all_reviews.append(&mut batch);

        next_page_token = page_json
            .get("nextPageToken")
            .and_then(|v| v.as_str())
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty());
        if next_page_token.is_none() {
            break;
        }
    }

    if all_reviews.is_empty() {
        return Err("Connected to Google Business Profile, but 0 reviews were returned for this location.".to_string());
    }

    let count = all_reviews.len() as i64;
    let computed_avg = all_reviews.iter().map(|r| r.rating).sum::<f64>() / (count as f64);

    Ok(ParsedStoreImport {
        store_name,
        store_subtitle: None,
        overall_rating: reported_avg.unwrap_or(computed_avg),
        total_review_count: reported_total.unwrap_or(count),
        review_qr_url: store_qr_url,
        read_reviews_qr_url: store_read_qr_url,
        source_label: "Google Business Profile Official API".to_string(),
        reviews: all_reviews,
    })
}

/// Runs the desktop OAuth 2.0 loopback browser consent flow (`127.0.0.1:ephemeral`) to exchange
/// `client_id` + `client_secret` for an access token, then syncs all Google Business reviews.
pub async fn run_google_oauth_desktop_flow_and_sync(
    client_id: &str,
    client_secret: &str,
    location_resource_override: Option<&str>,
) -> Result<(ParsedStoreImport, Value), String> {
    let cid = client_id.trim();
    let csec = client_secret.trim();
    if cid.is_empty() || csec.is_empty() {
        return Err("Both Google OAuth Client ID and Client Secret are required.".to_string());
    }

    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .map_err(|e| format!("Failed to bind local OAuth callback port: {}", e))?;
    let port = listener
        .local_addr()
        .map_err(|e| format!("Failed to read callback port: {}", e))?
        .port();
    let redirect_uri = format!("http://127.0.0.1:{}", port);

    let auth_url = format!(
        "https://accounts.google.com/o/oauth2/v2/auth?client_id={}&redirect_uri={}&response_type=code&scope={}&access_type=offline&prompt=consent",
        urlencoding::encode(cid),
        urlencoding::encode(&redirect_uri),
        urlencoding::encode("https://www.googleapis.com/auth/business.manage")
    );

    open::that(&auth_url).map_err(|e| {
        format!(
            "Could not launch browser for Google OAuth sign-in ({}). Open manually: {}",
            e, auth_url
        )
    })?;

    // Wait up to 180 seconds for Google's redirect with `?code=...`
    let (mut stream, _) = tokio::time::timeout(Duration::from_secs(180), listener.accept())
        .await
        .map_err(|_| "Timed out waiting for Google OAuth sign-in in your browser (3 minutes).".to_string())?
        .map_err(|e| format!("OAuth callback socket error: {}", e))?;

    let mut buf = vec![0u8; 4096];
    let n = stream
        .read(&mut buf)
        .await
        .map_err(|e| format!("Failed reading OAuth callback request: {}", e))?;
    let req_text = String::from_utf8_lossy(&buf[..n]);
    let first_line = req_text.lines().next().unwrap_or("");
    let path_and_query = first_line.split_whitespace().nth(1).unwrap_or("");

    let code_opt = path_and_query
        .split('?')
        .nth(1)
        .and_then(|qs| {
            qs.split('&').find_map(|pair| {
                let (k, v) = pair.split_once('=')?;
                if k == "code" {
                    urlencoding::decode(v).ok().map(|s| s.into_owned())
                } else {
                    None
                }
            })
        });

    let html_reply = if code_opt.is_some() {
        "HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\n\r\n<!DOCTYPE html><html><body style='font-family:sans-serif;padding:40px;text-align:center'><h2>Google Business Profile Connected</h2><p>You can close this browser tab and return to <strong>MyBestReviews</strong>.</p></body></html>"
    } else {
        "HTTP/1.1 400 Bad Request\r\nContent-Type: text/html; charset=utf-8\r\n\r\n<!DOCTYPE html><html><body style='font-family:sans-serif;padding:40px;text-align:center'><h2>Authorization Cancelled</h2><p>No authorization code received. Return to MyBestReviews to try again.</p></body></html>"
    };
    let _ = stream.write_all(html_reply.as_bytes()).await;
    let _ = stream.shutdown().await;

    let auth_code = code_opt.ok_or_else(|| "Google sign-in was cancelled or returned no code.".to_string())?;

    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(20))
        .build()
        .map_err(|e| format!("HTTP client error: {}", e))?;

    let token_resp = client
        .post("https://oauth2.googleapis.com/token")
        .form(&[
            ("code", auth_code.as_str()),
            ("client_id", cid),
            ("client_secret", csec),
            ("redirect_uri", redirect_uri.as_str()),
            ("grant_type", "authorization_code"),
        ])
        .send()
        .await
        .map_err(|e| format!("Token exchange network error: {}", e))?;

    if !token_resp.status().is_success() {
        let err_txt = token_resp.text().await.unwrap_or_default();
        return Err(format!("Google OAuth token exchange failed: {}", err_txt));
    }
    let token_json: Value = token_resp
        .json()
        .await
        .map_err(|e| format!("Invalid OAuth token JSON: {}", e))?;

    let access_token = token_json
        .get("access_token")
        .and_then(|v| v.as_str())
        .ok_or_else(|| "Google OAuth response did not include an access_token.".to_string())?;

    let imported = sync_google_business_with_token(access_token, location_resource_override, None, None).await?;
    let saved_creds = json!({
        "auth_method": "google_oauth",
        "client_id": cid,
        "has_refresh_token": token_json.get("refresh_token").is_some(),
        "refresh_token": token_json.get("refresh_token").cloned().unwrap_or(Value::Null),
        "location_resource": location_resource_override.unwrap_or(""),
    });

    Ok((imported, saved_creds))
}
