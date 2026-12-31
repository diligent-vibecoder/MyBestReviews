use crate::demo_data::{build_demo_reviews, default_demo_store_info, is_demo_qr_url};
use crate::language::{detect_review_language, is_short_review_text};
use crate::models::{
    JevScore, NewReviewInput, Platform, Review, ReviewWithScore, SelectionFilters, SelectionLayout,
    SelectionTab, StoreProfile,
};
use crate::poster_svg::is_appropriate_qr_url;
use chrono::Utc;
use rusqlite::{params, Connection, OptionalExtension};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;

#[derive(Clone)]
pub struct Database {
    db_path: PathBuf,
    conn: Arc<Mutex<Connection>>,
}

impl Database {
    pub fn new(db_path: &Path, seed_demo: bool) -> Result<Self, String> {
        if let Some(parent) = db_path.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|e| format!("Failed to create database directory '{}': {}", parent.display(), e))?;
        }
        let conn = Self::init_connection(db_path)?;
        let db = Self {
            db_path: db_path.to_path_buf(),
            conn: Arc::new(Mutex::new(conn)),
        };
        db.init_schema()?;
        if seed_demo {
            db.ensure_demo_seeded()?;
        }
        db.normalize_review_languages()?;
        Ok(db)
    }

    pub fn get_db_path(&self) -> PathBuf {
        self.db_path.clone()
    }

    fn init_connection(db_path: &Path) -> Result<Connection, String> {
        let conn = Connection::open(db_path)
            .map_err(|e| format!("Failed to open SQLite database '{}': {}", db_path.display(), e))?;
        conn.busy_timeout(Duration::from_millis(5000))
            .map_err(|e| format!("Failed to set SQLite busy_timeout: {}", e))?;
        conn.execute_batch(
            "PRAGMA journal_mode = WAL;
             PRAGMA synchronous = NORMAL;
             PRAGMA foreign_keys = ON;
             PRAGMA temp_store = MEMORY;
             PRAGMA cache_size = -8000;",
        )
        .map_err(|e| format!("Failed to configure SQLite PRAGMAs: {}", e))?;
        conn.set_prepared_statement_cache_capacity(32);
        Ok(conn)
    }

    fn open_conn(&self) -> Result<MutexGuard<'_, Connection>, String> {
        self.conn
            .lock()
            .map_err(|e| format!("SQLite connection mutex poisoned: {}", e))
    }

    fn init_schema(&self) -> Result<(), String> {
        let conn = self.open_conn()?;
        conn.execute_batch(
            r#"
            CREATE TABLE IF NOT EXISTS store_profiles (
                platform TEXT PRIMARY KEY,
                mode TEXT NOT NULL DEFAULT 'demo',
                store_name TEXT NOT NULL,
                store_subtitle TEXT NOT NULL DEFAULT '',
                store_subscript TEXT NOT NULL DEFAULT '',
                overall_rating REAL NOT NULL DEFAULT 4.8,
                total_review_count INTEGER NOT NULL DEFAULT 100,
                review_qr_url TEXT NOT NULL DEFAULT '',
                read_reviews_qr_url TEXT NOT NULL DEFAULT '',
                poster_locale TEXT NOT NULL DEFAULT 'en',
                source_label TEXT NOT NULL DEFAULT 'Demo Sample Dataset',
                captured_at TEXT NOT NULL,
                credentials_json TEXT NOT NULL DEFAULT '{}'
            );

            CREATE TABLE IF NOT EXISTS reviews (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                platform TEXT NOT NULL,
                is_demo INTEGER NOT NULL DEFAULT 0,
                external_uid TEXT NOT NULL,
                author_name TEXT NOT NULL,
                rating REAL NOT NULL,
                original_text TEXT NOT NULL,
                translated_text TEXT,
                owner_reply_text TEXT,
                owner_reply_at TEXT,
                published_at TEXT NOT NULL,
                raw_time_label TEXT NOT NULL DEFAULT '',
                detected_lang TEXT NOT NULL DEFAULT 'en',
                lang_overridden INTEGER NOT NULL DEFAULT 0,
                word_count INTEGER NOT NULL DEFAULT 0,
                char_count INTEGER NOT NULL DEFAULT 0,
                captured_at TEXT NOT NULL,
                UNIQUE(platform, is_demo, external_uid)
            );

            CREATE INDEX IF NOT EXISTS idx_reviews_platform_demo
                ON reviews(platform, is_demo);

            CREATE TABLE IF NOT EXISTS review_jev_scores (
                review_id INTEGER PRIMARY KEY REFERENCES reviews(id) ON DELETE CASCADE,
                model_used TEXT NOT NULL,
                clarity_score REAL NOT NULL,
                specificity_score REAL NOT NULL,
                warmth_score REAL NOT NULL,
                confidence REAL NOT NULL DEFAULT 0.0,
                specialty_prompt TEXT NOT NULL DEFAULT '',
                specialty_score REAL,
                scored_at TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS selection_tabs (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                platform TEXT NOT NULL,
                name TEXT NOT NULL,
                position INTEGER NOT NULL DEFAULT 0,
                filters_json TEXT NOT NULL,
                selected_review_ids_json TEXT NOT NULL,
                layout_json TEXT NOT NULL,
                updated_at TEXT NOT NULL
            );

            CREATE INDEX IF NOT EXISTS idx_selection_tabs_platform
                ON selection_tabs(platform, position, id);
            "#,
        )
        .map_err(|e| format!("Failed to initialize SQLite schema: {}", e))?;

        // Backwards-compatible migrations for columns added in newer releases
        let existing_cols: std::collections::HashSet<String> = {
            let mut stmt = conn
                .prepare("PRAGMA table_info(store_profiles)")
                .map_err(|e| format!("Failed to inspect store_profiles schema: {}", e))?;
            let cols = stmt
                .query_map([], |row| row.get::<_, String>(1))
                .map_err(|e| format!("Failed to read store_profiles columns: {}", e))?;
            cols.flatten().collect()
        };
        if !existing_cols.contains("read_reviews_qr_url") {
            conn.execute(
                "ALTER TABLE store_profiles ADD COLUMN read_reviews_qr_url TEXT NOT NULL DEFAULT ''",
                [],
            )
            .map_err(|e| format!("Failed migrating store_profiles.read_reviews_qr_url: {}", e))?;
        }
        if !existing_cols.contains("store_subscript") {
            conn.execute(
                "ALTER TABLE store_profiles ADD COLUMN store_subscript TEXT NOT NULL DEFAULT ''",
                [],
            )
            .map_err(|e| format!("Failed migrating store_profiles.store_subscript: {}", e))?;
        }

        Ok(())
    }

    /// Ensures existing non-overridden reviews follow the `< 5 words => "und" (Short)` rule
    /// and re-detects any 5+ word reviews that were previously left as `"und"`.
    fn normalize_review_languages(&self) -> Result<(), String> {
        let mut conn = self.open_conn()?;
        let rows_to_check: Vec<(i64, String, String)> = {
            let mut stmt = conn
                .prepare("SELECT id, original_text, detected_lang FROM reviews WHERE lang_overridden = 0")
                .map_err(|e| format!("Failed preparing review language normalization: {}", e))?;
            let mapped = stmt
                .query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))
                .map_err(|e| format!("Failed querying reviews for language normalization: {}", e))?;
            let mut out = Vec::new();
            for item in mapped {
                out.push(item.map_err(|e| format!("Row decode error: {}", e))?);
            }
            out
        };

        let mut updates: Vec<(i64, String)> = Vec::new();
        for (id, text, cur_lang) in rows_to_check {
            if is_short_review_text(&text) {
                if cur_lang != "und" {
                    updates.push((id, "und".to_string()));
                }
            } else if cur_lang == "und" {
                let redetected = detect_review_language(&text, None);
                if redetected != "und" {
                    updates.push((id, redetected));
                }
            }
        }

        if !updates.is_empty() {
            let tx = conn
                .transaction()
                .map_err(|e| format!("Failed starting language normalization tx: {}", e))?;
            {
                let mut upd = tx
                    .prepare("UPDATE reviews SET detected_lang = ?1 WHERE id = ?2")
                    .map_err(|e| format!("Failed preparing language update: {}", e))?;
                for (id, next_lang) in updates {
                    upd.execute(params![next_lang, id])
                        .map_err(|e| format!("Failed updating review language: {}", e))?;
                }
            }
            tx.commit()
                .map_err(|e| format!("Failed committing language normalization tx: {}", e))?;
        }
        Ok(())
    }

    pub fn ensure_demo_seeded(&self) -> Result<(), String> {
        for platform in [Platform::GoogleMaps, Platform::Tripadvisor] {
            let p_str = platform.as_str();
            let now = Utc::now().to_rfc3339();
            let (name, subtitle, rating, total_count, qr_url, read_qr_url) =
                default_demo_store_info(platform);

            {
                let conn = self.open_conn()?;
                let existing: Option<String> = conn
                    .query_row(
                        "SELECT platform FROM store_profiles WHERE platform = ?1",
                        params![p_str],
                        |row| row.get(0),
                    )
                    .optional()
                    .map_err(|e| format!("Query store_profiles failed: {}", e))?;

                if existing.is_none() {
                    conn.execute(
                        "INSERT INTO store_profiles (
                            platform, mode, store_name, store_subtitle, overall_rating,
                            total_review_count, review_qr_url, read_reviews_qr_url, poster_locale, source_label,
                            captured_at, credentials_json
                         ) VALUES (?1, 'demo', ?2, ?3, ?4, ?5, ?6, ?7, 'en', 'Demo Sample Dataset', ?8, '{}')",
                        params![p_str, name, subtitle, rating, total_count, qr_url, read_qr_url, now],
                    )
                    .map_err(|e| format!("Insert demo store_profile failed: {}", e))?;
                } else {
                    // Clean up any leftover demo QR URLs that leaked into live mode on older DBs
                    let row_opt: Option<(String, String, String)> = conn
                        .query_row(
                            "SELECT mode, review_qr_url, read_reviews_qr_url FROM store_profiles WHERE platform = ?1",
                            params![p_str],
                            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
                        )
                        .optional()
                        .map_err(|e| format!("Query store_profiles QR cleanup failed: {}", e))?;
                    if let Some((mode, rev_qr, read_qr)) = row_opt {
                        if mode == "live" {
                            let next_rev = if is_demo_qr_url(&rev_qr) { "" } else { rev_qr.as_str() };
                            let next_read = if is_demo_qr_url(&read_qr) { "" } else { read_qr.as_str() };
                            if next_rev != rev_qr || next_read != read_qr {
                                conn.execute(
                                    "UPDATE store_profiles SET review_qr_url = ?1, read_reviews_qr_url = ?2 WHERE platform = ?3",
                                    params![next_rev, next_read, p_str],
                                )
                                .map_err(|e| format!("Clean live demo QR URLs failed: {}", e))?;
                            }
                        }
                    }
                }
            }

            let seeds = build_demo_reviews(platform);
            let expected_uids: std::collections::HashSet<&str> =
                seeds.iter().map(|s| s.input.external_uid.as_str()).collect();
            let existing_demo = self.list_reviews_raw(platform, true)?;
            let existing_uids: std::collections::HashSet<&str> = existing_demo
                .iter()
                .map(|r| r.external_uid.as_str())
                .collect();

            if existing_uids != expected_uids {
                // Remove stale demo rows that are no longer in the current demo seed set
                {
                    let conn = self.open_conn()?;
                    for old in &existing_demo {
                        if !expected_uids.contains(old.external_uid.as_str()) {
                            conn.execute(
                                "DELETE FROM reviews WHERE id = ?1 AND is_demo = 1",
                                params![old.id],
                            )
                            .map_err(|e| format!("Failed to prune stale demo review: {}", e))?;
                        }
                    }
                }

                let inputs: Vec<NewReviewInput> = seeds.iter().map(|s| s.input.clone()).collect();
                self.upsert_reviews_batch(platform, true, &inputs, &now)?;

                // Pre-populate realistic Jev scores on demo reviews that don't yet have one
                let demo_reviews = self.list_reviews_raw(platform, true)?;
                let existing_scores = self.get_jev_scores_map(platform, true)?;
                let mut seed_by_uid = HashMap::new();
                for s in &seeds {
                    seed_by_uid.insert(
                        s.input.external_uid.as_str(),
                        (s.clarity, s.specificity, s.warmth),
                    );
                }
                for rev in &demo_reviews {
                    if existing_scores.contains_key(&rev.id) {
                        continue;
                    }
                    if let Some(&(cl, sp, wm)) = seed_by_uid.get(rev.external_uid.as_str()) {
                        self.upsert_jev_score(&JevScore {
                            review_id: rev.id,
                            model_used: "typesafe/jev-1.14 (demo)".to_string(),
                            clarity_score: cl,
                            specificity_score: sp,
                            warmth_score: wm,
                            confidence: 0.92,
                            specialty_prompt: String::new(),
                            specialty_score: None,
                            scored_at: now.clone(),
                        })?;
                    }
                }

                // If the store is in demo mode and existing tabs lost all their selected IDs during seed refresh, repopulate cleanly
                if let Ok(profile) = self.get_store_profile(platform) {
                    if profile.mode != "live" {
                        let valid_ids: std::collections::HashSet<i64> =
                            demo_reviews.iter().map(|r| r.id).collect();
                        let tabs = self.list_selection_tabs(platform)?;
                        for mut tab in tabs {
                            let before = tab.selected_review_ids.len();
                            tab.selected_review_ids.retain(|id| valid_ids.contains(id));
                            if tab.selected_review_ids.len() != before {
                                if tab.selected_review_ids.is_empty() {
                                    let picked: Vec<i64> = demo_reviews
                                        .iter()
                                        .filter(|r| {
                                            r.rating >= tab.filters.min_rating
                                                && r.word_count >= 10
                                                && (tab.filters.languages.is_empty()
                                                    || tab
                                                        .filters
                                                        .languages
                                                        .contains(&r.detected_lang))
                                        })
                                        .take(4)
                                        .map(|r| r.id)
                                        .collect();
                                    tab.selected_review_ids = picked;
                                }
                                let _ = self.update_selection_tab(&tab);
                            }
                        }
                    }
                }
            }

            let tabs = self.list_selection_tabs(platform)?;
            if tabs.is_empty() {
                let demo_reviews = self.list_reviews_raw(platform, true)?;
                let en_ids: Vec<i64> = demo_reviews
                    .iter()
                    .filter(|r| r.detected_lang == "en" && r.rating >= 5.0 && r.word_count >= 10)
                    .take(4)
                    .map(|r| r.id)
                    .collect();

                self.create_selection_tab(
                    platform,
                    "Main Display (English)",
                    SelectionFilters {
                        languages: vec!["en".to_string()],
                        min_rating: 5.0,
                        ..SelectionFilters::default()
                    },
                    en_ids,
                    SelectionLayout::default(),
                )?;

                let second_lang = if platform == Platform::GoogleMaps {
                    ("Vetrina Italiano", "it", "landscape", "split_sidebar")
                } else {
                    ("Vitrine Français", "fr", "landscape", "classic_grid")
                };
                let lang_ids: Vec<i64> = demo_reviews
                    .iter()
                    .filter(|r| r.detected_lang == second_lang.1 && r.rating >= 5.0 && r.word_count >= 10)
                    .take(3)
                    .map(|r| r.id)
                    .collect();

                self.create_selection_tab(
                    platform,
                    second_lang.0,
                    SelectionFilters {
                        languages: vec![second_lang.1.to_string()],
                        min_rating: 5.0,
                        ..SelectionFilters::default()
                    },
                    lang_ids,
                    SelectionLayout {
                        orientation: second_lang.2.to_string(),
                        template: second_lang.3.to_string(),
                        ..SelectionLayout::default()
                    },
                )?;
            }
        }
        Ok(())
    }

    pub fn count_reviews(&self, platform: Platform, is_demo: bool) -> Result<usize, String> {
        let conn = self.open_conn()?;
        let mut stmt = conn
            .prepare_cached("SELECT COUNT(*) FROM reviews WHERE platform = ?1 AND is_demo = ?2")
            .map_err(|e| format!("Failed to prepare count_reviews: {}", e))?;
        let cnt: i64 = stmt
            .query_row(
                params![platform.as_str(), if is_demo { 1 } else { 0 }],
                |row| row.get(0),
            )
            .map_err(|e| format!("Failed to count reviews: {}", e))?;
        Ok(cnt.max(0) as usize)
    }

    pub fn get_store_profile(&self, platform: Platform) -> Result<StoreProfile, String> {
        let conn = self.open_conn()?;
        let mut stmt = conn
            .prepare_cached(
                "SELECT platform, mode, store_name, store_subtitle, store_subscript, overall_rating,
                        total_review_count, review_qr_url, read_reviews_qr_url, poster_locale, source_label, captured_at,
                        (SELECT COUNT(*) FROM reviews WHERE platform = ?1 AND is_demo = 0),
                        (SELECT COUNT(*) FROM reviews WHERE platform = ?1 AND is_demo = 1)
                 FROM store_profiles WHERE platform = ?1",
            )
            .map_err(|e| format!("Prepare get_store_profile failed: {}", e))?;
        stmt.query_row(params![platform.as_str()], |row| {
            let live_cnt = row.get::<_, i64>(12)?.max(0) as usize;
            let demo_cnt = row.get::<_, i64>(13)?.max(0) as usize;
            Ok(StoreProfile {
                platform: row.get(0)?,
                mode: row.get(1)?,
                store_name: row.get(2)?,
                store_subtitle: row.get(3)?,
                store_subscript: row.get(4)?,
                overall_rating: row.get(5)?,
                total_review_count: row.get(6)?,
                review_qr_url: row.get(7)?,
                read_reviews_qr_url: row.get(8)?,
                poster_locale: row.get(9)?,
                source_label: row.get(10)?,
                captured_at: row.get(11)?,
                has_live_reviews: live_cnt > 0,
                live_review_count: live_cnt,
                demo_review_count: demo_cnt,
            })
        })
        .map_err(|e| format!("Failed to load store profile for {}: {}", platform.as_str(), e))
    }

    pub fn get_store_credentials(&self, platform: Platform) -> Result<Value, String> {
        let conn = self.open_conn()?;
        let raw: String = conn
            .query_row(
                "SELECT credentials_json FROM store_profiles WHERE platform = ?1",
                params![platform.as_str()],
                |row| row.get(0),
            )
            .unwrap_or_else(|_| "{}".to_string());
        Ok(serde_json::from_str(&raw).unwrap_or_else(|_| json!({})))
    }

    pub fn save_store_credentials(&self, platform: Platform, creds: &Value) -> Result<(), String> {
        let conn = self.open_conn()?;
        let s = serde_json::to_string(creds).unwrap_or_else(|_| "{}".to_string());
        conn.execute(
            "UPDATE store_profiles SET credentials_json = ?1 WHERE platform = ?2",
            params![s, platform.as_str()],
        )
        .map_err(|e| format!("Failed to save store credentials: {}", e))?;
        Ok(())
    }

    #[allow(clippy::too_many_arguments)]
    pub fn update_store_display_settings(
        &self,
        platform: Platform,
        store_name: Option<&str>,
        store_subtitle: Option<&str>,
        store_subscript: Option<&str>,
        review_qr_url: Option<&str>,
        read_reviews_qr_url: Option<&str>,
        poster_locale: Option<&str>,
        mode: Option<&str>,
    ) -> Result<StoreProfile, String> {
        let current = self.get_store_profile(platform)?;
        let next_mode = match mode {
            Some("live") => {
                if !current.has_live_reviews {
                    return Err(
                        "Cannot switch to Live Mode until real verified reviews have been imported or synced."
                            .to_string(),
                    );
                }
                "live".to_string()
            }
            Some("demo") => "demo".to_string(),
            _ => current.mode.clone(),
        };

        let (_, _, _, _, demo_qr, demo_read_qr) = default_demo_store_info(platform);
        let next_name = store_name
            .map(|s| s.trim())
            .filter(|s| !s.is_empty())
            .unwrap_or(&current.store_name)
            .to_string();
        let next_sub = store_subtitle
            .map(|s| s.trim().to_string())
            .unwrap_or(current.store_subtitle);
        let next_subscr = store_subscript
            .map(|s| s.trim().to_string())
            .unwrap_or(current.store_subscript);
        let mut next_qr = review_qr_url
            .map(|s| s.trim().to_string())
            .unwrap_or(current.review_qr_url);
        let mut next_read_qr = read_reviews_qr_url
            .map(|s| s.trim().to_string())
            .unwrap_or(current.read_reviews_qr_url);

        if next_mode == "live" {
            if is_demo_qr_url(&next_qr) {
                next_qr.clear();
            }
            if is_demo_qr_url(&next_read_qr) {
                next_read_qr.clear();
            }
        } else if current.mode == "live" && next_mode == "demo" {
            if review_qr_url.is_none() && next_qr.is_empty() {
                next_qr = demo_qr.to_string();
            }
            if read_reviews_qr_url.is_none() && next_read_qr.is_empty() {
                next_read_qr = demo_read_qr.to_string();
            }
        }

        let next_locale = poster_locale
            .map(|s| s.trim().to_lowercase())
            .filter(|s| !s.is_empty())
            .unwrap_or(current.poster_locale);

        {
            let conn = self.open_conn()?;
            conn.execute(
                "UPDATE store_profiles
                 SET mode = ?1, store_name = ?2, store_subtitle = ?3, store_subscript = ?4, review_qr_url = ?5, read_reviews_qr_url = ?6, poster_locale = ?7
                 WHERE platform = ?8",
                params![
                    next_mode,
                    next_name,
                    next_sub,
                    next_subscr,
                    next_qr,
                    next_read_qr,
                    next_locale,
                    platform.as_str()
                ],
            )
            .map_err(|e| format!("Failed to update store display settings: {}", e))?;
        }

        self.get_store_profile(platform)
    }

    #[allow(clippy::too_many_arguments)]
    pub fn set_live_store_snapshot(
        &self,
        platform: Platform,
        store_name: &str,
        store_subtitle: Option<&str>,
        overall_rating: f64,
        total_review_count: i64,
        review_qr_url: Option<&str>,
        read_reviews_qr_url: Option<&str>,
        source_label: &str,
        captured_at: &str,
        reviews: &[NewReviewInput],
        replace_existing_live: bool,
    ) -> Result<StoreProfile, String> {
        if reviews.is_empty() {
            return Err("No valid reviews were found in the provided source.".to_string());
        }

        if replace_existing_live {
            let conn = self.open_conn()?;
            conn.execute(
                "DELETE FROM reviews WHERE platform = ?1 AND is_demo = 0",
                params![platform.as_str()],
            )
            .map_err(|e| format!("Failed to clear previous live reviews: {}", e))?;
        }

        self.upsert_reviews_batch(platform, false, reviews, captured_at)?;

        let current = self.get_store_profile(platform)?;
        let clean_name = if store_name.trim().is_empty() {
            current.store_name
        } else {
            store_name.trim().to_string()
        };
        let clean_sub = store_subtitle
            .map(|s| s.trim().to_string())
            .unwrap_or(current.store_subtitle);
        let clean_qr = review_qr_url
            .map(|s| s.trim())
            .filter(|s| is_appropriate_qr_url(s, false))
            .unwrap_or("")
            .to_string();
        let clean_read_qr = read_reviews_qr_url
            .map(|s| s.trim())
            .filter(|s| is_appropriate_qr_url(s, false))
            .unwrap_or("")
            .to_string();

        {
            let conn = self.open_conn()?;
            conn.execute(
                "UPDATE store_profiles
                 SET mode = 'live',
                     store_name = ?1,
                     store_subtitle = ?2,
                     overall_rating = ?3,
                     total_review_count = ?4,
                     review_qr_url = ?5,
                     read_reviews_qr_url = ?6,
                     source_label = ?7,
                     captured_at = ?8
                 WHERE platform = ?9",
                params![
                    clean_name,
                    clean_sub,
                    (overall_rating * 100.0).round() / 100.0,
                    total_review_count.max(reviews.len() as i64),
                    clean_qr,
                    clean_read_qr,
                    source_label,
                    captured_at,
                    platform.as_str()
                ],
            )
            .map_err(|e| format!("Failed to update live store profile: {}", e))?;
        }

        // If any selection tab currently points only to demo review IDs (or is empty), auto-pick top 4 live reviews
        let live_reviews = self.list_reviews_raw(platform, false)?;
        let live_id_set: std::collections::HashSet<i64> = live_reviews.iter().map(|r| r.id).collect();
        let tabs = self.list_selection_tabs(platform)?;
        for mut tab in tabs {
            tab.selected_review_ids.retain(|id| live_id_set.contains(id));
            if tab.selected_review_ids.is_empty() {
                let matching: Vec<i64> = live_reviews
                    .iter()
                    .filter(|r| {
                        !r.original_text.trim().is_empty()
                            && r.rating >= tab.filters.min_rating
                            && (tab.filters.languages.is_empty()
                                || tab.filters.languages.contains(&r.detected_lang))
                    })
                    .take(4)
                    .map(|r| r.id)
                    .collect();
                tab.selected_review_ids = if matching.is_empty() {
                    live_reviews
                        .iter()
                        .filter(|r| !r.original_text.trim().is_empty())
                        .take(4)
                        .map(|r| r.id)
                        .collect()
                } else {
                    matching
                };
                if tab.filters.languages.len() == 1
                    && !live_reviews
                        .iter()
                        .any(|r| r.detected_lang == tab.filters.languages[0])
                {
                    tab.filters.languages.clear();
                }
                let _ = self.update_selection_tab(&tab);
            }
        }

        self.get_store_profile(platform)
    }

    /// Inserts immutable reviews. If an `external_uid` already exists, it is ignored (`INSERT OR IGNORE`)
    /// so historical reviews and their cached Jev scores are preserved without allowing text edits.
    pub fn upsert_reviews_batch(
        &self,
        platform: Platform,
        is_demo: bool,
        reviews: &[NewReviewInput],
        captured_at: &str,
    ) -> Result<usize, String> {
        let mut conn = self.open_conn()?;
        let tx = conn
            .transaction()
            .map_err(|e| format!("Failed to start SQLite transaction: {}", e))?;

        let mut inserted = 0usize;
        {
            let mut stmt = tx
                .prepare(
                    "INSERT OR IGNORE INTO reviews (
                        platform, is_demo, external_uid, author_name, rating,
                        original_text, translated_text, owner_reply_text, owner_reply_at,
                        published_at, raw_time_label, detected_lang, lang_overridden,
                        word_count, char_count, captured_at
                    ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, 0, ?13, ?14, ?15)",
                )
                .map_err(|e| format!("Failed to prepare review insert: {}", e))?;

            for r in reviews {
                let word_count = r
                    .original_text
                    .split_whitespace()
                    .filter(|w| w.chars().any(|c| c.is_alphanumeric()))
                    .count();
                let char_count = r.original_text.chars().count();
                let effective_lang = if is_short_review_text(&r.original_text) {
                    "und"
                } else {
                    r.detected_lang.as_str()
                };
                let rating_clamped = r.rating.clamp(1.0, 5.0);
                let rows = stmt
                    .execute(params![
                        platform.as_str(),
                        if is_demo { 1 } else { 0 },
                        r.external_uid,
                        r.author_name.trim(),
                        rating_clamped,
                        r.original_text,
                        r.translated_text,
                        r.owner_reply_text,
                        r.owner_reply_at,
                        r.published_at,
                        r.raw_time_label,
                        effective_lang,
                        word_count as i64,
                        char_count as i64,
                        captured_at,
                    ])
                    .map_err(|e| format!("Failed to insert review '{}': {}", r.external_uid, e))?;
                inserted += rows;
            }
        }

        tx.commit()
            .map_err(|e| format!("Failed to commit reviews transaction: {}", e))?;
        Ok(inserted)
    }

    /// The ONLY allowed mutation on an existing review: reassigning its detected ISO language badge
    /// (for example when a 1-word review like "Super!" or "Top!" needs re-bucketing).
    /// Review text, author, rating, and date remain strictly read-only.
    pub fn update_review_language(&self, review_id: i64, new_lang: &str) -> Result<(), String> {
        let clean = new_lang.trim().to_lowercase();
        if clean.len() < 2 || clean.len() > 5 || !clean.chars().all(|c| c.is_ascii_alphabetic()) {
            return Err(format!("Invalid language tag '{}'.", new_lang));
        }
        let conn = self.open_conn()?;
        let changed = conn
            .execute(
                "UPDATE reviews SET detected_lang = ?1, lang_overridden = 1 WHERE id = ?2",
                params![clean, review_id],
            )
            .map_err(|e| format!("Failed to update review language tag: {}", e))?;
        if changed == 0 {
            return Err(format!("Review #{} not found.", review_id));
        }
        Ok(())
    }

    pub fn list_reviews_raw(&self, platform: Platform, is_demo: bool) -> Result<Vec<Review>, String> {
        let conn = self.open_conn()?;
        let mut stmt = conn
            .prepare_cached(
                "SELECT id, platform, is_demo, external_uid, author_name, rating,
                        original_text, translated_text, owner_reply_text, owner_reply_at,
                        published_at, raw_time_label, detected_lang, lang_overridden,
                        word_count, char_count, captured_at
                 FROM reviews
                 WHERE platform = ?1 AND is_demo = ?2
                 ORDER BY published_at DESC, id DESC",
            )
            .map_err(|e| format!("Prepare list_reviews_raw failed: {}", e))?;

        let rows = stmt
            .query_map(
                params![platform.as_str(), if is_demo { 1 } else { 0 }],
                |row| {
                    Ok(Review {
                        id: row.get(0)?,
                        platform: row.get(1)?,
                        is_demo: row.get::<_, i64>(2)? != 0,
                        external_uid: row.get(3)?,
                        author_name: row.get(4)?,
                        rating: row.get(5)?,
                        original_text: row.get(6)?,
                        translated_text: row.get(7)?,
                        owner_reply_text: row.get(8)?,
                        owner_reply_at: row.get(9)?,
                        published_at: row.get(10)?,
                        raw_time_label: row.get(11)?,
                        detected_lang: row.get(12)?,
                        lang_overridden: row.get::<_, i64>(13)? != 0,
                        word_count: row.get::<_, i64>(14)?.max(0) as usize,
                        char_count: row.get::<_, i64>(15)?.max(0) as usize,
                        captured_at: row.get(16)?,
                    })
                },
            )
            .map_err(|e| format!("Query list_reviews_raw failed: {}", e))?;

        let mut out = Vec::new();
        for r in rows {
            out.push(r.map_err(|e| format!("Row decode error: {}", e))?);
        }
        Ok(out)
    }

    pub fn upsert_jev_score(&self, score: &JevScore) -> Result<(), String> {
        let conn = self.open_conn()?;
        conn.execute(
            "INSERT INTO review_jev_scores (
                review_id, model_used, clarity_score, specificity_score, warmth_score,
                confidence, specialty_prompt, specialty_score, scored_at
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)
             ON CONFLICT(review_id) DO UPDATE SET
                model_used = excluded.model_used,
                clarity_score = excluded.clarity_score,
                specificity_score = excluded.specificity_score,
                warmth_score = excluded.warmth_score,
                confidence = excluded.confidence,
                specialty_prompt = excluded.specialty_prompt,
                specialty_score = excluded.specialty_score,
                scored_at = excluded.scored_at",
            params![
                score.review_id,
                score.model_used,
                score.clarity_score,
                score.specificity_score,
                score.warmth_score,
                score.confidence,
                score.specialty_prompt,
                score.specialty_score,
                score.scored_at,
            ],
        )
        .map_err(|e| format!("Failed to save Jev score: {}", e))?;
        Ok(())
    }

    pub fn get_jev_scores_map(&self, platform: Platform, is_demo: bool) -> Result<HashMap<i64, JevScore>, String> {
        let conn = self.open_conn()?;
        let mut stmt = conn
            .prepare_cached(
                "SELECT s.review_id, s.model_used, s.clarity_score, s.specificity_score,
                        s.warmth_score, s.confidence, s.specialty_prompt, s.specialty_score, s.scored_at
                 FROM review_jev_scores s
                 INNER JOIN reviews r ON r.id = s.review_id
                 WHERE r.platform = ?1 AND r.is_demo = ?2",
            )
            .map_err(|e| format!("Prepare get_jev_scores_map failed: {}", e))?;

        let rows = stmt
            .query_map(
                params![platform.as_str(), if is_demo { 1 } else { 0 }],
                |row| {
                    Ok(JevScore {
                        review_id: row.get(0)?,
                        model_used: row.get(1)?,
                        clarity_score: row.get(2)?,
                        specificity_score: row.get(3)?,
                        warmth_score: row.get(4)?,
                        confidence: row.get(5)?,
                        specialty_prompt: row.get(6)?,
                        specialty_score: row.get(7)?,
                        scored_at: row.get(8)?,
                    })
                },
            )
            .map_err(|e| format!("Query get_jev_scores_map failed: {}", e))?;

        let mut map = HashMap::new();
        for item in rows {
            let s = item.map_err(|e| format!("JevScore decode error: {}", e))?;
            map.insert(s.review_id, s);
        }
        Ok(map)
    }

    pub fn list_reviews_with_scores(
        &self,
        platform: Platform,
        is_demo: bool,
    ) -> Result<Vec<ReviewWithScore>, String> {
        let conn = self.open_conn()?;
        let mut stmt = conn
            .prepare_cached(
                "SELECT r.id, r.platform, r.is_demo, r.external_uid, r.author_name, r.rating,
                        r.original_text, r.translated_text, r.owner_reply_text, r.owner_reply_at,
                        r.published_at, r.raw_time_label, r.detected_lang, r.lang_overridden,
                        r.word_count, r.char_count, r.captured_at,
                        s.model_used, s.clarity_score, s.specificity_score,
                        s.warmth_score, s.confidence, s.specialty_prompt, s.specialty_score, s.scored_at
                 FROM reviews r
                 LEFT JOIN review_jev_scores s ON s.review_id = r.id
                 WHERE r.platform = ?1 AND r.is_demo = ?2
                 ORDER BY r.published_at DESC, r.id DESC",
            )
            .map_err(|e| format!("Prepare list_reviews_with_scores failed: {}", e))?;

        let rows = stmt
            .query_map(
                params![platform.as_str(), if is_demo { 1 } else { 0 }],
                |row| {
                    let id: i64 = row.get(0)?;
                    let review = Review {
                        id,
                        platform: row.get(1)?,
                        is_demo: row.get::<_, i64>(2)? != 0,
                        external_uid: row.get(3)?,
                        author_name: row.get(4)?,
                        rating: row.get(5)?,
                        original_text: row.get(6)?,
                        translated_text: row.get(7)?,
                        owner_reply_text: row.get(8)?,
                        owner_reply_at: row.get(9)?,
                        published_at: row.get(10)?,
                        raw_time_label: row.get(11)?,
                        detected_lang: row.get(12)?,
                        lang_overridden: row.get::<_, i64>(13)? != 0,
                        word_count: row.get::<_, i64>(14)?.max(0) as usize,
                        char_count: row.get::<_, i64>(15)?.max(0) as usize,
                        captured_at: row.get(16)?,
                    };
                    let model_used: Option<String> = row.get(17)?;
                    let jev = if let Some(m) = model_used {
                        Some(JevScore {
                            review_id: id,
                            model_used: m,
                            clarity_score: row.get(18)?,
                            specificity_score: row.get(19)?,
                            warmth_score: row.get(20)?,
                            confidence: row.get(21)?,
                            specialty_prompt: row.get(22)?,
                            specialty_score: row.get(23)?,
                            scored_at: row.get(24)?,
                        })
                    } else {
                        None
                    };
                    Ok(ReviewWithScore {
                        review,
                        jev,
                        composite_score: None,
                        lang_rank: None,
                        lang_total: None,
                    })
                },
            )
            .map_err(|e| format!("Query list_reviews_with_scores failed: {}", e))?;

        let mut out = Vec::new();
        for r in rows {
            out.push(r.map_err(|e| format!("ReviewWithScore decode error: {}", e))?);
        }
        Ok(out)
    }

    pub fn list_reviews_for_active_mode(&self, platform: Platform) -> Result<Vec<ReviewWithScore>, String> {
        let profile = self.get_store_profile(platform)?;
        self.list_reviews_with_scores(platform, profile.mode != "live")
    }

    pub fn list_selection_tabs(&self, platform: Platform) -> Result<Vec<SelectionTab>, String> {
        let conn = self.open_conn()?;
        let mut stmt = conn
            .prepare_cached(
                "SELECT id, platform, name, position, filters_json, selected_review_ids_json, layout_json, updated_at
                 FROM selection_tabs
                 WHERE platform = ?1
                 ORDER BY position ASC, id ASC",
            )
            .map_err(|e| format!("Prepare list_selection_tabs failed: {}", e))?;

        let rows = stmt
            .query_map(params![platform.as_str()], |row| {
                let filters_str: String = row.get(4)?;
                let ids_str: String = row.get(5)?;
                let layout_str: String = row.get(6)?;
                Ok(SelectionTab {
                    id: row.get(0)?,
                    platform: row.get(1)?,
                    name: row.get(2)?,
                    position: row.get(3)?,
                    filters: serde_json::from_str(&filters_str).unwrap_or_default(),
                    selected_review_ids: serde_json::from_str(&ids_str).unwrap_or_default(),
                    layout: serde_json::from_str(&layout_str).unwrap_or_default(),
                    updated_at: row.get(7)?,
                })
            })
            .map_err(|e| format!("Query list_selection_tabs failed: {}", e))?;

        let mut out = Vec::new();
        for item in rows {
            out.push(item.map_err(|e| format!("SelectionTab decode error: {}", e))?);
        }
        Ok(out)
    }

    pub fn get_selection_tab(&self, tab_id: i64) -> Result<SelectionTab, String> {
        let conn = self.open_conn()?;
        let mut stmt = conn
            .prepare_cached(
                "SELECT id, platform, name, position, filters_json, selected_review_ids_json, layout_json, updated_at
                 FROM selection_tabs WHERE id = ?1",
            )
            .map_err(|e| format!("Prepare get_selection_tab failed: {}", e))?;
        stmt.query_row(params![tab_id], |row| {
            let filters_str: String = row.get(4)?;
            let ids_str: String = row.get(5)?;
            let layout_str: String = row.get(6)?;
            Ok(SelectionTab {
                id: row.get(0)?,
                platform: row.get(1)?,
                name: row.get(2)?,
                position: row.get(3)?,
                filters: serde_json::from_str(&filters_str).unwrap_or_default(),
                selected_review_ids: serde_json::from_str(&ids_str).unwrap_or_default(),
                layout: serde_json::from_str(&layout_str).unwrap_or_default(),
                updated_at: row.get(7)?,
            })
        })
        .map_err(|e| format!("Selection tab #{} not found: {}", tab_id, e))
    }

    pub fn create_selection_tab(
        &self,
        platform: Platform,
        name: &str,
        filters: SelectionFilters,
        selected_review_ids: Vec<i64>,
        layout: SelectionLayout,
    ) -> Result<SelectionTab, String> {
        let clean_name = if name.trim().is_empty() {
            "New Selection"
        } else {
            name.trim()
        };
        let new_id = {
            let conn = self.open_conn()?;
            let max_pos: i64 = conn
                .query_row(
                    "SELECT COALESCE(MAX(position), -1) FROM selection_tabs WHERE platform = ?1",
                    params![platform.as_str()],
                    |row| row.get(0),
                )
                .unwrap_or(-1);

            let now = Utc::now().to_rfc3339();
            let filters_json = serde_json::to_string(&filters).unwrap_or_else(|_| "{}".to_string());
            let ids_json =
                serde_json::to_string(&selected_review_ids).unwrap_or_else(|_| "[]".to_string());
            let layout_json = serde_json::to_string(&layout).unwrap_or_else(|_| "{}".to_string());

            conn.execute(
                "INSERT INTO selection_tabs (platform, name, position, filters_json, selected_review_ids_json, layout_json, updated_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                params![
                    platform.as_str(),
                    clean_name,
                    max_pos + 1,
                    filters_json,
                    ids_json,
                    layout_json,
                    now
                ],
            )
            .map_err(|e| format!("Failed to create selection tab: {}", e))?;

            conn.last_insert_rowid()
        };
        self.get_selection_tab(new_id)
    }

    pub fn update_selection_tab(&self, tab: &SelectionTab) -> Result<SelectionTab, String> {
        let now = Utc::now().to_rfc3339();
        let clean_name = if tab.name.trim().is_empty() {
            "Unnamed Selection".to_string()
        } else {
            tab.name.trim().to_string()
        };
        // Deduplicate selected_review_ids while preserving exact manual order
        let mut seen = std::collections::HashSet::new();
        let ordered_unique: Vec<i64> = tab
            .selected_review_ids
            .iter()
            .copied()
            .filter(|id| seen.insert(*id))
            .collect();

        let filters_json = serde_json::to_string(&tab.filters).unwrap_or_else(|_| "{}".to_string());
        let ids_json = serde_json::to_string(&ordered_unique).unwrap_or_else(|_| "[]".to_string());
        let layout_json = serde_json::to_string(&tab.layout).unwrap_or_else(|_| "{}".to_string());

        {
            let conn = self.open_conn()?;
            let mut stmt = conn
                .prepare_cached(
                    "UPDATE selection_tabs
                     SET name = ?1, filters_json = ?2, selected_review_ids_json = ?3, layout_json = ?4, updated_at = ?5
                     WHERE id = ?6",
                )
                .map_err(|e| format!("Failed to prepare update_selection_tab: {}", e))?;
            let changed = stmt
                .execute(params![
                    &clean_name,
                    filters_json,
                    ids_json,
                    layout_json,
                    &now,
                    tab.id
                ])
                .map_err(|e| format!("Failed to update selection tab #{}: {}", tab.id, e))?;

            if changed == 0 {
                return Err(format!("Selection tab #{} not found.", tab.id));
            }
        }
        Ok(SelectionTab {
            id: tab.id,
            platform: tab.platform.clone(),
            name: clean_name,
            position: tab.position,
            filters: tab.filters.clone(),
            selected_review_ids: ordered_unique,
            layout: tab.layout.clone(),
            updated_at: now,
        })
    }

    pub fn delete_selection_tab(&self, tab_id: i64) -> Result<(), String> {
        let existing = self.get_selection_tab(tab_id)?;
        let platform = Platform::from_str_lossy(&existing.platform)?;
        let all_tabs = self.list_selection_tabs(platform)?;
        if all_tabs.len() <= 1 {
            return Err("At least one selection tab must remain for each store.".to_string());
        }
        let conn = self.open_conn()?;
        conn.execute("DELETE FROM selection_tabs WHERE id = ?1", params![tab_id])
            .map_err(|e| format!("Failed to delete selection tab: {}", e))?;
        Ok(())
    }
}
