use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Platform {
    GoogleMaps,
    Tripadvisor,
}

impl Platform {
    pub fn as_str(&self) -> &'static str {
        match self {
            Platform::GoogleMaps => "google_maps",
            Platform::Tripadvisor => "tripadvisor",
        }
    }

    pub fn display_name(&self) -> &'static str {
        match self {
            Platform::GoogleMaps => "Google Maps",
            Platform::Tripadvisor => "Tripadvisor",
        }
    }

    pub fn from_str_lossy(raw: &str) -> Result<Self, String> {
        match raw.trim().to_lowercase().as_str() {
            "google_maps" | "google" | "googlemaps" | "gmaps" => Ok(Platform::GoogleMaps),
            "tripadvisor" | "trip_advisor" | "ta" => Ok(Platform::Tripadvisor),
            other => Err(format!(
                "Unsupported platform '{}'. Expected 'google_maps' or 'tripadvisor'.",
                other
            )),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StoreProfile {
    pub platform: String,
    pub mode: String, // "demo" | "live"
    pub store_name: String,
    pub store_subtitle: String,
    #[serde(default)]
    pub store_subscript: String,
    pub overall_rating: f64,
    pub total_review_count: i64,
    pub review_qr_url: String,
    #[serde(default)]
    pub read_reviews_qr_url: String,
    pub poster_locale: String, // "en" | "it" | "fr" | "de" | "es" | "pt" | "nl"
    pub source_label: String,
    pub captured_at: String,
    pub has_live_reviews: bool,
    pub live_review_count: usize,
    pub demo_review_count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Review {
    pub id: i64,
    pub platform: String,
    pub is_demo: bool,
    pub external_uid: String,
    pub author_name: String,
    pub rating: f64,
    pub original_text: String,
    pub translated_text: Option<String>,
    pub owner_reply_text: Option<String>,
    pub owner_reply_at: Option<String>,
    pub published_at: String,
    pub raw_time_label: String,
    pub detected_lang: String,
    pub lang_overridden: bool,
    pub word_count: usize,
    pub char_count: usize,
    pub captured_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NewReviewInput {
    pub external_uid: String,
    pub author_name: String,
    pub rating: f64,
    pub original_text: String,
    pub translated_text: Option<String>,
    pub owner_reply_text: Option<String>,
    pub owner_reply_at: Option<String>,
    pub published_at: String,
    pub raw_time_label: String,
    pub detected_lang: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JevScore {
    pub review_id: i64,
    pub model_used: String,
    pub clarity_score: f64,
    pub specificity_score: f64,
    pub warmth_score: f64,
    pub confidence: f64,
    pub specialty_prompt: String,
    pub specialty_score: Option<f64>,
    pub scored_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReviewWithScore {
    #[serde(flatten)]
    pub review: Review,
    pub jev: Option<JevScore>,
    pub composite_score: Option<f64>,
    #[serde(default)]
    pub lang_rank: Option<usize>,
    #[serde(default)]
    pub lang_total: Option<usize>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JevQueryLevelProb {
    pub label: String,
    pub probability: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JevQueryBreakdown {
    pub key: String,
    pub title: String,
    pub query_type: String, // "score" | "noul"
    pub instructions: String,
    pub normalized_score: f64,
    pub confidence: f64,
    pub winning_label: String,
    pub levels: Vec<JevQueryLevelProb>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JevTestResult {
    pub original_text: String,
    pub translated_text: Option<String>,
    pub detected_lang: String,
    pub detected_lang_name: String,
    pub word_count: usize,
    pub char_count: usize,
    pub rating: f64,
    pub live_jev_ran: bool,
    pub model_used: Option<String>,
    pub queries: Vec<JevQueryBreakdown>,
    pub preset_scores: Option<serde_json::Value>,
    pub request_payload: Option<serde_json::Value>,
    pub raw_response: Option<serde_json::Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SelectionFilters {
    /// Empty vector = "All / Mixed Languages". Otherwise ISO-639-1 language codes (e.g. ["en"], ["it", "fr"]).
    #[serde(default)]
    pub languages: Vec<String>,
    #[serde(default = "default_min_rating")]
    pub min_rating: f64,
    /// "all" | "30d" | "6m" | "12m" | "custom"
    #[serde(default = "default_date_preset")]
    pub date_preset: String,
    #[serde(default)]
    pub date_from: Option<String>,
    #[serde(default)]
    pub date_to: Option<String>,
    /// "best_overall" | "short_punchy" | "detailed_stories" | "most_recent"
    #[serde(default = "default_ranking_preset")]
    pub ranking_preset: String,
    #[serde(default)]
    pub specialty_prompt: String,
    #[serde(default = "default_hide_empty")]
    pub hide_empty_text: bool,
}

fn default_min_rating() -> f64 {
    4.0
}
fn default_date_preset() -> String {
    "all".to_string()
}
fn default_ranking_preset() -> String {
    "most_recent".to_string()
}
fn default_hide_empty() -> bool {
    true
}

impl Default for SelectionFilters {
    fn default() -> Self {
        Self {
            languages: Vec::new(),
            min_rating: default_min_rating(),
            date_preset: default_date_preset(),
            date_from: None,
            date_to: None,
            ranking_preset: default_ranking_preset(),
            specialty_prompt: String::new(),
            hide_empty_text: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SelectionLayout {
    /// "classic_grid" | "split_sidebar" | "spotlight_hero"
    #[serde(default = "default_template")]
    pub template: String,
    /// "a4" | "letter" | "screen"
    #[serde(default = "default_page_format")]
    pub page_format: String,
    /// "portrait" | "landscape"
    #[serde(default = "default_orientation")]
    pub orientation: String,
    /// "compact" | "standard" | "large" | "hero"
    #[serde(default = "default_header_size")]
    pub header_size: String,
    /// "auto_fit" | "manual"
    #[serde(default = "default_font_mode")]
    pub font_mode: String,
    #[serde(default = "default_manual_font_pt")]
    pub manual_font_pt: f32,
    #[serde(default = "default_true")]
    pub show_qr_on_main: bool,
    #[serde(default)]
    pub show_read_qr_on_main: bool,
    #[serde(default)]
    pub show_owner_replies: bool,
    #[serde(default)]
    pub use_google_translation: bool,
    #[serde(default = "default_true")]
    pub show_language_flags: bool,
}

fn default_template() -> String {
    "classic_grid".to_string()
}
fn default_page_format() -> String {
    "a4".to_string()
}
fn default_orientation() -> String {
    "portrait".to_string()
}
fn default_header_size() -> String {
    "standard".to_string()
}
fn default_font_mode() -> String {
    "auto_fit".to_string()
}
fn default_manual_font_pt() -> f32 {
    11.5
}
fn default_true() -> bool {
    true
}

impl Default for SelectionLayout {
    fn default() -> Self {
        Self {
            template: default_template(),
            page_format: default_page_format(),
            orientation: default_orientation(),
            header_size: default_header_size(),
            font_mode: default_font_mode(),
            manual_font_pt: default_manual_font_pt(),
            show_qr_on_main: true,
            show_read_qr_on_main: false,
            show_owner_replies: false,
            use_google_translation: false,
            show_language_flags: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SelectionTab {
    pub id: i64,
    pub platform: String,
    pub name: String,
    pub position: i64,
    pub filters: SelectionFilters,
    pub selected_review_ids: Vec<i64>,
    pub layout: SelectionLayout,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LayoutFitReport {
    pub fits_on_single_page: bool,
    pub effective_font_pt: f32,
    pub columns_used: usize,
    pub selected_count: usize,
    pub used_height_pt: f32,
    pub available_height_pt: f32,
    pub overflow_pt: f32,
    pub page_width_pt: f32,
    pub page_height_pt: f32,
    pub is_demo_watermarked: bool,
    pub warning_message: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PosterCardsRegion {
    pub x_pt: f32,
    pub y_pt: f32,
    pub width_pt: f32,
    pub avail_height_pt: f32,
    pub gap_pt: f32,
    pub column_width_pt: f32,
    pub columns: usize,
    pub spotlight_first: bool,
    pub embedded_store_card_h_pt: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PosterCardSlot {
    pub review_id: i64,
    pub index: usize,
    pub col: usize,
    pub x_pt: f32,
    pub y_pt: f32,
    pub width_pt: f32,
    pub height_pt: f32,
    pub is_spotlight: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PosterEditHotspot {
    /// "store_info" | "qr_url" | "read_qr_url"
    pub kind: String,
    pub x_pt: f32,
    pub y_pt: f32,
    pub width_pt: f32,
    pub height_pt: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PosterRenderResult {
    pub main_poster_svg: String,
    pub standalone_qr_svg: String,
    pub fit_report: LayoutFitReport,
    pub cards_region: PosterCardsRegion,
    pub card_slots: Vec<PosterCardSlot>,
    pub main_edit_hotspots: Vec<PosterEditHotspot>,
    pub qr_card_edit_hotspots: Vec<PosterEditHotspot>,
}
