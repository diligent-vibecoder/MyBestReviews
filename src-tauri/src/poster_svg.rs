use crate::demo_data::is_demo_qr_url;
use crate::models::{
    LayoutFitReport, Platform, PosterCardSlot, PosterCardsRegion, PosterEditHotspot,
    PosterRenderResult, Review, SelectionLayout, StoreProfile,
};
use crate::poster_locales::{
    format_based_on_reviews, format_calendar_date, format_captured_footer, get_poster_strings,
};
use ab_glyph::{Font, FontRef, PxScale, ScaleFont};
use qrcode::{EcLevel, QrCode};
use std::fmt::Write as _;
use std::sync::OnceLock;

pub const FONT_INTER_REGULAR: &[u8] = include_bytes!("../fonts/Inter-Regular.ttf");
pub const FONT_INTER_SEMIBOLD: &[u8] = include_bytes!("../fonts/Inter-SemiBold.ttf");
pub const FONT_INTER_BOLD: &[u8] = include_bytes!("../fonts/Inter-Bold.ttf");

#[derive(Clone, Copy)]
pub enum FontWeight {
    Regular,
    SemiBold,
    Bold,
}

struct LoadedFonts {
    regular: FontRef<'static>,
    semibold: FontRef<'static>,
    bold: FontRef<'static>,
}

static LOADED_FONTS: OnceLock<LoadedFonts> = OnceLock::new();

fn fonts() -> &'static LoadedFonts {
    LOADED_FONTS.get_or_init(|| LoadedFonts {
        regular: FontRef::try_from_slice(FONT_INTER_REGULAR).expect("Valid Inter-Regular.ttf"),
        semibold: FontRef::try_from_slice(FONT_INTER_SEMIBOLD).expect("Valid Inter-SemiBold.ttf"),
        bold: FontRef::try_from_slice(FONT_INTER_BOLD).expect("Valid Inter-Bold.ttf"),
    })
}

fn is_cjk_or_fullwidth_char(ch: char) -> bool {
    let u = ch as u32;
    matches!(
        u,
        0x1100..=0x115F     // Hangul Jamo
        | 0x2E80..=0x303F   // CJK Radicals, Kangxi, Symbols & Punctuation (。、「」)
        | 0x3040..=0x33FF   // Hiragana, Katakana, Bopomofo, Hangul Compat, Enclosed CJK
        | 0x3400..=0x4DBF   // CJK Unified Ideographs Extension A
        | 0x4E00..=0x9FFF   // CJK Unified Ideographs
        | 0xA960..=0xA97F   // Hangul Jamo Extended-A
        | 0xAC00..=0xD7AF   // Hangul Syllables
        | 0xF900..=0xFAFF   // CJK Compatibility Ideographs
        | 0xFE10..=0xFE19   // Vertical forms
        | 0xFE30..=0xFE6F   // CJK Compatibility Forms & Small Form Variants
        | 0xFF01..=0xFF60   // Fullwidth ASCII variants (，！？（）：；)
        | 0xFFE0..=0xFFE6   // Fullwidth symbol variants
        | 0x1F300..=0x1FAFF // Emoji & Pictographs
        | 0x20000..=0x323AF // CJK Unified Ideographs Extensions B..H
    )
}

fn is_cjk_no_line_start(ch: char) -> bool {
    matches!(
        ch,
        '。' | '，' | '、' | '！' | '？' | '；' | '：' | '）' | '」' | '』' | '】' | '》' | '〉' | '〕' | '・' | '…'
    )
}

fn is_cjk_no_line_end(ch: char) -> bool {
    matches!(ch, '（' | '「' | '『' | '【' | '《' | '〈' | '〔')
}

/// Tokenizes a single paragraph into `(unit, space_before)` segments.
/// - Pure Latin/space-delimited words stay intact as space-separated word units.
/// - CJK / fullwidth characters become individual breakable units (with closing punctuation
///   like `。` and `，` attached to the preceding character and opening brackets attached to
///   the following character) so unspaced Chinese/Japanese/Korean paragraphs wrap cleanly inside cards.
fn tokenize_paragraph_for_wrap(paragraph: &str) -> Vec<(String, bool)> {
    let mut out: Vec<(String, bool)> = Vec::new();

    for (ws_idx, ws_chunk) in paragraph.split_whitespace().enumerate() {
        if !ws_chunk.chars().any(is_cjk_or_fullwidth_char) {
            out.push((ws_chunk.to_string(), ws_idx > 0));
            continue;
        }

        let mut first_in_chunk = true;
        let mut latin_buf = String::new();
        let mut pending_open_prefix = String::new();

        let flush_latin = |buf: &mut String,
                           open_prefix: &mut String,
                           first: &mut bool,
                           out_vec: &mut Vec<(String, bool)>| {
            if !buf.is_empty() {
                let mut unit = std::mem::take(open_prefix);
                unit.push_str(buf);
                buf.clear();
                let need_space = *first && ws_idx > 0;
                *first = false;
                out_vec.push((unit, need_space));
            }
        };

        for ch in ws_chunk.chars() {
            if is_cjk_no_line_start(ch) {
                if !latin_buf.is_empty() {
                    latin_buf.push(ch);
                    flush_latin(
                        &mut latin_buf,
                        &mut pending_open_prefix,
                        &mut first_in_chunk,
                        &mut out,
                    );
                } else if !pending_open_prefix.is_empty() {
                    pending_open_prefix.push(ch);
                } else if let Some(last) = out.last_mut() {
                    last.0.push(ch);
                } else {
                    let need_space = first_in_chunk && ws_idx > 0;
                    first_in_chunk = false;
                    out.push((ch.to_string(), need_space));
                }
            } else if is_cjk_no_line_end(ch) {
                flush_latin(
                    &mut latin_buf,
                    &mut pending_open_prefix,
                    &mut first_in_chunk,
                    &mut out,
                );
                pending_open_prefix.push(ch);
            } else if is_cjk_or_fullwidth_char(ch) {
                flush_latin(
                    &mut latin_buf,
                    &mut pending_open_prefix,
                    &mut first_in_chunk,
                    &mut out,
                );
                let mut unit = std::mem::take(&mut pending_open_prefix);
                unit.push(ch);
                let need_space = first_in_chunk && ws_idx > 0;
                first_in_chunk = false;
                out.push((unit, need_space));
            } else {
                latin_buf.push(ch);
            }
        }

        flush_latin(
            &mut latin_buf,
            &mut pending_open_prefix,
            &mut first_in_chunk,
            &mut out,
        );
        if !pending_open_prefix.is_empty() {
            let need_space = first_in_chunk && ws_idx > 0;
            out.push((pending_open_prefix, need_space));
        }
    }

    out
}

fn scaled_font_for(weight: FontWeight, size_pt: f32) -> ab_glyph::PxScaleFont<&'static FontRef<'static>> {
    let f = match weight {
        FontWeight::Regular => &fonts().regular,
        FontWeight::SemiBold => &fonts().semibold,
        FontWeight::Bold => &fonts().bold,
    };
    let units_per_em = f.units_per_em().unwrap_or(1000.0);
    let height_unscaled = f.height_unscaled();
    let px_scale = PxScale::from(size_pt * (height_unscaled / units_per_em));
    f.as_scaled(px_scale)
}

#[inline]
fn advance_char_width_raw(
    ch: char,
    scaled: &ab_glyph::PxScaleFont<&'static FontRef<'static>>,
    size_pt: f32,
    width: f32,
    prev_glyph: Option<ab_glyph::GlyphId>,
) -> (f32, Option<ab_glyph::GlyphId>) {
    if is_cjk_or_fullwidth_char(ch) {
        return (width + size_pt * 1.02, None);
    }
    let gid = scaled.glyph_id(ch);
    if gid.0 == 0 {
        let delta = if ch.is_whitespace() {
            size_pt * 0.28
        } else {
            size_pt * 0.68
        };
        return (width + delta, None);
    }
    let mut next_w = width;
    if let Some(prev) = prev_glyph {
        next_w += scaled.kern(prev, gid);
    }
    next_w += scaled.h_advance(gid);
    (next_w, Some(gid))
}

#[inline]
fn advance_str_width_raw(
    text: &str,
    scaled: &ab_glyph::PxScaleFont<&'static FontRef<'static>>,
    size_pt: f32,
    mut width: f32,
    mut prev_glyph: Option<ab_glyph::GlyphId>,
) -> (f32, Option<ab_glyph::GlyphId>) {
    for ch in text.chars() {
        let (nw, ng) = advance_char_width_raw(ch, scaled, size_pt, width, prev_glyph);
        width = nw;
        prev_glyph = ng;
    }
    (width, prev_glyph)
}

/// Measures exact horizontal advance width in points (`pt`) using the bundled Inter TrueType font
/// for Latin/European glyphs and fullwidth (`1.02 em`) metrics for CJK / fullwidth glyphs that are
/// rendered via system CJK fallback fonts.
pub fn measure_text_width_pt(text: &str, weight: FontWeight, size_pt: f32) -> f32 {
    let scaled = scaled_font_for(weight, size_pt);
    let (width, _) = advance_str_width_raw(text, &scaled, size_pt, 0.0, None);
    // Add 3% safety cushion for subtle cross-engine kerning/subpixel differences
    width * 1.03
}

/// Wraps text deterministically into lines that fit `max_width_pt` WITHOUT ever dropping or truncating a word.
/// Supports both space-delimited languages and unspaced CJK text (Chinese, Japanese, Korean).
/// Uses O(N) incremental glyph-advance accumulation (zero per-word string allocations or re-scans).
pub fn wrap_text_lines(
    text: &str,
    max_width_pt: f32,
    weight: FontWeight,
    size_pt: f32,
) -> Vec<String> {
    let safe_max = max_width_pt.max(36.0);
    let scaled = scaled_font_for(weight, size_pt);
    let mut lines = Vec::new();

    for paragraph in text.split('\n') {
        let trimmed_p = paragraph.trim();
        if trimmed_p.is_empty() {
            if !lines.is_empty() {
                lines.push(String::new());
            }
            continue;
        }

        let mut current = String::new();
        let mut cur_raw_w = 0.0f32;
        let mut cur_prev_glyph: Option<ab_glyph::GlyphId> = None;

        for (unit, space_before) in tokenize_paragraph_for_wrap(trimmed_p) {
            let (base_w, base_glyph) = if current.is_empty() {
                (0.0, None)
            } else if space_before {
                advance_char_width_raw(' ', &scaled, size_pt, cur_raw_w, cur_prev_glyph)
            } else {
                (cur_raw_w, cur_prev_glyph)
            };
            let (cand_w, cand_glyph) =
                advance_str_width_raw(&unit, &scaled, size_pt, base_w, base_glyph);

            if cand_w * 1.03 <= safe_max {
                if !current.is_empty() && space_before {
                    current.push(' ');
                }
                current.push_str(&unit);
                cur_raw_w = cand_w;
                cur_prev_glyph = cand_glyph;
            } else {
                if !current.is_empty() {
                    lines.push(std::mem::take(&mut current));
                }
                let (unit_w, unit_glyph) =
                    advance_str_width_raw(&unit, &scaled, size_pt, 0.0, None);
                // If an individual unbroken token (e.g. a very long URL) exceeds `safe_max`, break it by character
                if unit_w * 1.03 > safe_max {
                    let mut chunk = String::new();
                    let mut chunk_w = 0.0f32;
                    let mut chunk_glyph: Option<ab_glyph::GlyphId> = None;
                    for ch in unit.chars() {
                        let (next_w, next_g) =
                            advance_char_width_raw(ch, &scaled, size_pt, chunk_w, chunk_glyph);
                        if !chunk.is_empty() && next_w * 1.03 > safe_max {
                            lines.push(std::mem::take(&mut chunk));
                            let (solo_w, solo_g) =
                                advance_char_width_raw(ch, &scaled, size_pt, 0.0, None);
                            chunk.push(ch);
                            chunk_w = solo_w;
                            chunk_glyph = solo_g;
                        } else {
                            chunk.push(ch);
                            chunk_w = next_w;
                            chunk_glyph = next_g;
                        }
                    }
                    current = chunk;
                    cur_raw_w = chunk_w;
                    cur_prev_glyph = chunk_glyph;
                } else {
                    current = unit;
                    cur_raw_w = unit_w;
                    cur_prev_glyph = unit_glyph;
                }
            }
        }
        if !current.is_empty() {
            lines.push(current);
        }
    }

    if lines.is_empty() {
        lines.push(String::new());
    }
    lines
}

fn xml_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 8);
    for ch in s.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            _ => out.push(ch),
        }
    }
    out
}

#[derive(Clone, Copy)]
struct BrandTheme {
    platform: Platform,
    page_bg: &'static str,
    header_bg: &'static str,
    header_border: &'static str,
    card_bg: &'static str,
    card_border: &'static str,
    card_shadow: &'static str,
    accent: &'static str,
    accent_soft: &'static str,
    rating_fill: &'static str,
    rating_empty: &'static str,
    ink: &'static str,
    ink_muted: &'static str,
    ink_faint: &'static str,
    reply_bg: &'static str,
}

fn theme_for(platform: Platform) -> BrandTheme {
    match platform {
        Platform::GoogleMaps => BrandTheme {
            platform,
            page_bg: "#F8FAFD",
            header_bg: "#FFFFFF",
            header_border: "#D6E2F5",
            card_bg: "#FFFFFF",
            card_border: "#DCE4F0",
            card_shadow: "#E8EEF7",
            accent: "#1A73E8",
            accent_soft: "#E8F0FE",
            rating_fill: "#FBBC04",
            rating_empty: "#E2E8F0",
            ink: "#1F2937",
            ink_muted: "#4B5563",
            ink_faint: "#6B7280",
            reply_bg: "#F3F6FC",
        },
        Platform::Tripadvisor => BrandTheme {
            platform,
            page_bg: "#F3FAF7",
            header_bg: "#FFFFFF",
            header_border: "#BCE6D4",
            card_bg: "#FFFFFF",
            card_border: "#CAE7DA",
            card_shadow: "#E1F2EA",
            accent: "#00AA6C",
            accent_soft: "#E2F7EE",
            rating_fill: "#00AA6C",
            rating_empty: "#D5EAE1",
            ink: "#072614",
            ink_muted: "#2E4C3B",
            ink_faint: "#557563",
            reply_bg: "#EEF8F3",
        },
    }
}

pub fn page_dimensions_pt(page_format: &str, orientation: &str) -> (f32, f32) {
    let is_landscape = orientation.trim().eq_ignore_ascii_case("landscape");
    let (short_side, long_side) = match page_format.trim().to_lowercase().as_str() {
        "letter" => (612.0, 792.0),   // 8.5 x 11 in
        "screen" => (540.0, 960.0),   // 9:16 / 16:9 high-DPI vector canvas
        _ => (595.28, 841.89),        // A4 (210 x 297 mm)
    };
    if is_landscape {
        (long_side, short_side)
    } else {
        (short_side, long_side)
    }
}

/// Renders a tiny, crisp 3:2 pure-vector language flag at `(x, y)` with width `w` (`h = w * 2/3`).
/// Uses 100% geometric SVG primitives (no emoji fonts) so flags render identically across Linux,
/// Windows, macOS WebViews and `usvg` -> `svg2pdf` vector PDF exports.
fn render_language_flag_svg(
    svg: &mut String,
    lang_code: &str,
    x: f32,
    y: f32,
    w: f32,
    clip_id: &str,
) {
    let code = lang_code.trim().to_lowercase();
    if code.is_empty() {
        return;
    }

    let scale = (w / 18.0).max(0.1);
    let _ = write!(
        svg,
        r#"<g class="poster-lang-flag" data-lang="{}" transform="translate({:.2},{:.2}) scale({:.4})"><clipPath id="{}"><rect x="0" y="0" width="18" height="12" rx="2.0"/></clipPath><g clip-path="url(#{})">"#,
        xml_escape(&code),
        x,
        y,
        scale,
        clip_id,
        clip_id
    );

    match code.as_str() {
        "en" => {
            svg.push_str(
                r##"<rect width="18" height="12" fill="#012169"/><path d="M0,0 L18,12 M18,0 L0,12" stroke="#FFFFFF" stroke-width="2.4"/><path d="M0,0 L18,12 M18,0 L0,12" stroke="#C8102E" stroke-width="1.1"/><path d="M9,0 V12 M0,6 H18" stroke="#FFFFFF" stroke-width="3.8"/><path d="M9,0 V12 M0,6 H18" stroke="#C8102E" stroke-width="2.2"/>"##,
            );
        }
        "it" => {
            svg.push_str(
                r##"<rect x="0" y="0" width="6" height="12" fill="#009246"/><rect x="6" y="0" width="6" height="12" fill="#FFFFFF"/><rect x="12" y="0" width="6" height="12" fill="#CE2B37"/>"##,
            );
        }
        "fr" => {
            svg.push_str(
                r##"<rect x="0" y="0" width="6" height="12" fill="#002395"/><rect x="6" y="0" width="6" height="12" fill="#FFFFFF"/><rect x="12" y="0" width="6" height="12" fill="#ED2939"/>"##,
            );
        }
        "de" => {
            svg.push_str(
                r##"<rect x="0" y="0" width="18" height="4" fill="#111827"/><rect x="0" y="4" width="18" height="4" fill="#DD0000"/><rect x="0" y="8" width="18" height="4" fill="#FFCE00"/>"##,
            );
        }
        "es" => {
            svg.push_str(
                r##"<rect width="18" height="12" fill="#AA151B"/><rect x="0" y="3" width="18" height="6" fill="#F1BF00"/><rect x="4.2" y="4.6" width="1.8" height="2.8" rx="0.6" fill="#AA151B"/>"##,
            );
        }
        "pt" => {
            svg.push_str(
                r##"<rect x="0" y="0" width="7" height="12" fill="#006600"/><rect x="7" y="0" width="11" height="12" fill="#FF0000"/><circle cx="7" cy="6" r="2.2" fill="#FFCC00"/><circle cx="7" cy="6" r="1.1" fill="#FFFFFF"/>"##,
            );
        }
        "nl" => {
            svg.push_str(
                r##"<rect x="0" y="0" width="18" height="4" fill="#AE1C28"/><rect x="0" y="4" width="18" height="4" fill="#FFFFFF"/><rect x="0" y="8" width="18" height="4" fill="#21468B"/>"##,
            );
        }
        "pl" => {
            svg.push_str(
                r##"<rect x="0" y="0" width="18" height="6" fill="#FFFFFF"/><rect x="0" y="6" width="18" height="6" fill="#DC143C"/>"##,
            );
        }
        "el" => {
            svg.push_str(
                r##"<rect width="18" height="12" fill="#0D5EAF"/><path d="M0,2.67 H18 M0,5.33 H18 M0,8.0 H18 M0,10.67 H18" stroke="#FFFFFF" stroke-width="1.33"/><rect width="6.7" height="6.7" fill="#0D5EAF"/><path d="M3.35,0 V6.7 M0,3.35 H6.7" stroke="#FFFFFF" stroke-width="1.35"/>"##,
            );
        }
        "ja" => {
            svg.push_str(
                r##"<rect width="18" height="12" fill="#FFFFFF"/><circle cx="9" cy="6" r="3.4" fill="#BC002D"/>"##,
            );
        }
        "zh" => {
            svg.push_str(
                r##"<rect width="18" height="12" fill="#DE2910"/><circle cx="4.2" cy="4.0" r="1.7" fill="#FFDE00"/><circle cx="7.4" cy="1.9" r="0.6" fill="#FFDE00"/><circle cx="8.5" cy="3.4" r="0.6" fill="#FFDE00"/><circle cx="8.3" cy="5.2" r="0.6" fill="#FFDE00"/><circle cx="7.1" cy="6.5" r="0.6" fill="#FFDE00"/>"##,
            );
        }
        "ko" => {
            svg.push_str(
                r##"<rect width="18" height="12" fill="#FFFFFF"/><circle cx="9" cy="6" r="3.0" fill="#CD2E3A"/><path d="M6,6 A3,3 0 0,0 12,6 A1.5,1.5 0 0,1 9,6 A1.5,1.5 0 0,0 6,6 Z" fill="#0047A0"/>"##,
            );
        }
        "ru" => {
            svg.push_str(
                r##"<rect x="0" y="0" width="18" height="4" fill="#FFFFFF"/><rect x="0" y="4" width="18" height="4" fill="#0039A6"/><rect x="0" y="8" width="18" height="4" fill="#D52B1E"/>"##,
            );
        }
        "ar" => {
            svg.push_str(
                r##"<rect width="18" height="12" fill="#006C35"/><rect x="3.5" y="8.2" width="11" height="1.2" rx="0.6" fill="#FFFFFF"/><text x="9" y="6.8" text-anchor="middle" font-family="Inter, 'Noto Sans CJK TC', 'Noto Sans CJK SC', 'Noto Sans CJK JP', 'Noto Sans CJK KR', 'PingFang TC', 'PingFang SC', 'Hiragino Sans', 'Microsoft JhengHei', 'Microsoft YaHei', 'Malgun Gothic', 'Droid Sans Fallback', sans-serif" font-weight="700" font-size="4.8" fill="#FFFFFF">AR</text>"##,
            );
        }
        "sv" => {
            svg.push_str(
                r##"<rect width="18" height="12" fill="#006AA7"/><path d="M6.5,0 V12 M0,6 H18" stroke="#FECC02" stroke-width="2.4"/>"##,
            );
        }
        "da" => {
            svg.push_str(
                r##"<rect width="18" height="12" fill="#C8102E"/><path d="M6.5,0 V12 M0,6 H18" stroke="#FFFFFF" stroke-width="2.2"/>"##,
            );
        }
        "fi" => {
            svg.push_str(
                r##"<rect width="18" height="12" fill="#FFFFFF"/><path d="M6.5,0 V12 M0,6 H18" stroke="#003580" stroke-width="2.5"/>"##,
            );
        }
        "no" => {
            svg.push_str(
                r##"<rect width="18" height="12" fill="#BA0C2F"/><path d="M6.5,0 V12 M0,6 H18" stroke="#FFFFFF" stroke-width="3.0"/><path d="M6.5,0 V12 M0,6 H18" stroke="#00205B" stroke-width="1.5"/>"##,
            );
        }
        "cs" => {
            svg.push_str(
                r##"<rect x="0" y="0" width="18" height="6" fill="#FFFFFF"/><rect x="0" y="6" width="18" height="6" fill="#D7141A"/><polygon points="0,0 9,6 0,12" fill="#11457E"/>"##,
            );
        }
        "hu" => {
            svg.push_str(
                r##"<rect x="0" y="0" width="18" height="4" fill="#CE2939"/><rect x="0" y="4" width="18" height="4" fill="#FFFFFF"/><rect x="0" y="8" width="18" height="4" fill="#477050"/>"##,
            );
        }
        "ro" => {
            svg.push_str(
                r##"<rect x="0" y="0" width="6" height="12" fill="#002B7F"/><rect x="6" y="0" width="6" height="12" fill="#FCD116"/><rect x="12" y="0" width="6" height="12" fill="#CE1126"/>"##,
            );
        }
        "tr" => {
            svg.push_str(
                r##"<rect width="18" height="12" fill="#E30A17"/><circle cx="7.4" cy="6" r="3.0" fill="#FFFFFF"/><circle cx="8.3" cy="6" r="2.4" fill="#E30A17"/><circle cx="11.3" cy="6" r="1.0" fill="#FFFFFF"/>"##,
            );
        }
        "uk" => {
            svg.push_str(
                r##"<rect x="0" y="0" width="18" height="6" fill="#0057B7"/><rect x="0" y="6" width="18" height="6" fill="#FFD700"/>"##,
            );
        }
        "he" => {
            svg.push_str(
                r##"<rect width="18" height="12" fill="#FFFFFF"/><rect x="0" y="1.4" width="18" height="1.7" fill="#0038B8"/><rect x="0" y="8.9" width="18" height="1.7" fill="#0038B8"/><polygon points="9,3.8 11,7.2 7,7.2" fill="none" stroke="#0038B8" stroke-width="0.8"/><polygon points="9,8.2 11,4.8 7,4.8" fill="none" stroke="#0038B8" stroke-width="0.8"/>"##,
            );
        }
        "bg" => {
            svg.push_str(
                r##"<rect x="0" y="0" width="18" height="4" fill="#FFFFFF"/><rect x="0" y="4" width="18" height="4" fill="#00966E"/><rect x="0" y="8" width="18" height="4" fill="#D62612"/>"##,
            );
        }
        "lt" => {
            svg.push_str(
                r##"<rect x="0" y="0" width="18" height="4" fill="#FDB913"/><rect x="0" y="4" width="18" height="4" fill="#006A44"/><rect x="0" y="8" width="18" height="4" fill="#C1272D"/>"##,
            );
        }
        "lv" => {
            svg.push_str(
                r##"<rect width="18" height="12" fill="#9E3039"/><rect x="0" y="4.8" width="18" height="2.4" fill="#FFFFFF"/>"##,
            );
        }
        "et" => {
            svg.push_str(
                r##"<rect x="0" y="0" width="18" height="4" fill="#0072CE"/><rect x="0" y="4" width="18" height="4" fill="#111827"/><rect x="0" y="8" width="18" height="4" fill="#FFFFFF"/>"##,
            );
        }
        "id" => {
            svg.push_str(
                r##"<rect x="0" y="0" width="18" height="6" fill="#CE1126"/><rect x="0" y="6" width="18" height="6" fill="#FFFFFF"/>"##,
            );
        }
        "th" => {
            svg.push_str(
                r##"<rect width="18" height="12" fill="#A51931"/><rect x="0" y="2" width="18" height="8" fill="#F4F5F8"/><rect x="0" y="4" width="18" height="4" fill="#2D2A4A"/>"##,
            );
        }
        "und" => {
            svg.push_str(r##"<rect width="18" height="12" fill="#B8C2CC"/>"##);
        }
        other => {
            let short = other
                .chars()
                .take(2)
                .collect::<String>()
                .to_uppercase();
            let _ = write!(
                svg,
                r##"<rect width="18" height="12" fill="#F1F5F9"/><text x="9" y="8.2" text-anchor="middle" font-family="Inter, 'Noto Sans CJK TC', 'Noto Sans CJK SC', 'Noto Sans CJK JP', 'Noto Sans CJK KR', 'PingFang TC', 'PingFang SC', 'Hiragino Sans', 'Microsoft JhengHei', 'Microsoft YaHei', 'Malgun Gothic', 'Droid Sans Fallback', sans-serif" font-weight="700" font-size="6.3" fill="#475569">{}</text>"##,
                xml_escape(&short)
            );
        }
    }

    svg.push_str(
        r##"</g><rect x="0.35" y="0.35" width="17.3" height="11.3" rx="1.8" fill="none" stroke="#94A3B8" stroke-width="0.7"/></g>"##,
    );
}

/// Renders 5 Google Gold Stars or 5 Tripadvisor Emerald Rating Bubbles at `(x, y)` (top-left of row).
fn render_rating_icons_svg(
    svg: &mut String,
    theme: &BrandTheme,
    x: f32,
    y: f32,
    icon_size: f32,
    rating: f64,
    clip_id_prefix: &str,
) {
    let gap = icon_size * 0.22;
    let clamped = rating.clamp(0.0, 5.0) as f32;

    for i in 0..5 {
        let ix = x + (i as f32) * (icon_size + gap);
        let fill_frac = (clamped - (i as f32)).clamp(0.0, 1.0);

        match theme.platform {
            Platform::GoogleMaps => {
                // 5-pointed star polygon normalized to [0..24, 0..24]
                let scale = icon_size / 24.0;
                let star_pts = "12,1.8 15.09,8.06 22,9.07 17,13.94 18.18,20.82 12,17.57 5.82,20.82 7,13.94 2,9.07 8.91,8.06";
                let _ = write!(
                    svg,
                    r#"<g transform="translate({:.2},{:.2}) scale({:.4})">"#,
                    ix, y, scale
                );
                let _ = write!(
                    svg,
                    r#"<polygon points="{}" fill="{}"/>"#,
                    star_pts, theme.rating_empty
                );
                if fill_frac >= 0.99 {
                    let _ = write!(
                        svg,
                        r#"<polygon points="{}" fill="{}"/>"#,
                        star_pts, theme.rating_fill
                    );
                } else if fill_frac > 0.01 {
                    let cid = format!("{}_s{}", clip_id_prefix, i);
                    let _ = write!(
                        svg,
                        r#"<clipPath id="{}"><rect x="0" y="0" width="{:.2}" height="24"/></clipPath><polygon points="{}" fill="{}" clip-path="url(#{})"/>"#,
                        cid,
                        24.0 * fill_frac,
                        star_pts,
                        theme.rating_fill,
                        cid
                    );
                }
                svg.push_str("</g>");
            }
            Platform::Tripadvisor => {
                // Tripadvisor signature concentric emerald bubble
                let cx = ix + icon_size * 0.5;
                let cy = y + icon_size * 0.5;
                let outer_r = icon_size * 0.45;
                let inner_r = icon_size * 0.29;
                let stroke_w = (icon_size * 0.11).max(1.1);

                let ring_color = if fill_frac > 0.05 {
                    theme.rating_fill
                } else {
                    theme.rating_empty
                };
                let _ = write!(
                    svg,
                    r##"<circle cx="{:.2}" cy="{:.2}" r="{:.2}" fill="#FFFFFF" stroke="{}" stroke-width="{:.2}"/>"##,
                    cx, cy, outer_r, ring_color, stroke_w
                );
                if fill_frac >= 0.95 {
                    let _ = write!(
                        svg,
                        r#"<circle cx="{:.2}" cy="{:.2}" r="{:.2}" fill="{}"/>"#,
                        cx, cy, inner_r, theme.rating_fill
                    );
                } else if fill_frac > 0.05 {
                    let cid = format!("{}_b{}", clip_id_prefix, i);
                    let _ = write!(
                        svg,
                        r#"<clipPath id="{}"><rect x="{:.2}" y="{:.2}" width="{:.2}" height="{:.2}"/></clipPath><circle cx="{:.2}" cy="{:.2}" r="{:.2}" fill="{}" clip-path="url(#{})"/>"#,
                        cid,
                        cx - inner_r,
                        cy - inner_r,
                        (inner_r * 2.0) * fill_frac,
                        inner_r * 2.0,
                        cx,
                        cy,
                        inner_r,
                        theme.rating_fill,
                        cid
                    );
                }
            }
        }
    }
}

/// Validates that `raw` is a well-formed public `http://` or `https://` URL appropriate for a
/// customer-facing storefront QR code.
/// - Empty strings, non-URL text, `localhost`, raw IP addresses, single-label hosts, and dummy/local
///   domains (`*.local`, `example.com`, etc.) are always rejected.
/// - Demo sample URLs are accepted ONLY while in Demo Mode (`allow_demo_urls == true`), and rejected
///   as soon as the user leaves Demo Mode (`allow_demo_urls == false`).
pub fn is_appropriate_qr_url(raw: &str, allow_demo_urls: bool) -> bool {
    validated_qr_code(raw, allow_demo_urls).is_some()
}

fn validated_qr_code(raw: &str, allow_demo_urls: bool) -> Option<QrCode> {
    let trimmed = raw.trim();
    if trimmed.is_empty()
        || trimmed.len() > 1024
        || trimmed.chars().any(|c| c.is_whitespace() || c.is_control())
    {
        return None;
    }

    if !allow_demo_urls && is_demo_qr_url(trimmed) {
        return None;
    }

    let rest = if trimmed.len() > 8 && trimmed[..8].eq_ignore_ascii_case("https://") {
        &trimmed[8..]
    } else if trimmed.len() > 7 && trimmed[..7].eq_ignore_ascii_case("http://") {
        &trimmed[7..]
    } else {
        return None;
    };

    let authority_end = rest.find(['/', '?', '#']).unwrap_or(rest.len());
    let authority = &rest[..authority_end];
    if authority.is_empty() || authority.contains('@') || authority.starts_with('[') {
        return None;
    }

    let host = if let Some((h, port_str)) = authority.split_once(':') {
        if port_str.is_empty()
            || !port_str.chars().all(|c| c.is_ascii_digit())
            || port_str.parse::<u16>().ok().filter(|&p| p > 0).is_none()
        {
            return None;
        }
        h
    } else {
        authority
    };

    if host.is_empty() || host.starts_with('.') || host.ends_with('.') {
        return None;
    }

    let host_lower = host.to_ascii_lowercase();
    if matches!(
        host_lower.as_str(),
        "localhost" | "example.com" | "example.org" | "example.net"
    ) || host_lower.ends_with(".example.com")
        || host_lower.ends_with(".example.org")
        || host_lower.ends_with(".example.net")
    {
        return None;
    }

    let labels: Vec<&str> = host_lower.split('.').collect();
    if labels.len() < 2 {
        return None;
    }
    for lbl in &labels {
        if lbl.is_empty()
            || lbl.len() > 63
            || lbl.starts_with('-')
            || lbl.ends_with('-')
            || !lbl
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '-' || (!c.is_ascii() && c.is_alphanumeric()))
        {
            return None;
        }
    }

    let tld = *labels.last()?;
    if tld.len() < 2 || tld.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    let valid_tld_chars = tld.chars().all(|c| c.is_ascii_alphabetic() || (!c.is_ascii() && c.is_alphabetic()))
        || (tld.starts_with("xn--") && tld.len() > 4);
    if !valid_tld_chars {
        return None;
    }
    if matches!(
        tld,
        "local" | "localhost" | "invalid" | "test" | "example" | "internal" | "lan" | "home" | "arpa"
    ) {
        return None;
    }

    let code = QrCode::with_error_correction_level(trimmed.as_bytes(), EcLevel::M).ok()?;
    if code.width() == 0 {
        return None;
    }
    Some(code)
}

/// Renders an unmistakable error-highlighted "missing image" placeholder inside `(x, y, box_size, box_size)`
/// whenever a QR link is empty, invalid, or unset after exiting Demo Mode.
fn render_missing_qr_placeholder_svg(
    svg: &mut String,
    x: f32,
    y: f32,
    box_size: f32,
    missing_lines: (&str, &str),
) {
    let rx = (box_size * 0.075).clamp(4.0, 11.0);
    let border_w = (box_size * 0.022).clamp(1.2, 2.4);
    let dash_on = (box_size * 0.075).clamp(3.6, 8.0);
    let dash_off = (box_size * 0.05).clamp(2.4, 5.5);

    svg.push_str(r#"<g class="poster-qr-missing">"#);
    let _ = write!(
        svg,
        r##"<rect x="{:.2}" y="{:.2}" width="{:.2}" height="{:.2}" rx="{:.2}" fill="#FEF2F2" stroke="#DC2626" stroke-width="{:.2}" stroke-dasharray="{:.1} {:.1}"/>"##,
        x, y, box_size, box_size, rx, border_w, dash_on, dash_off
    );

    // Classic missing-image corner-to-corner cross lines
    let inset = (box_size * 0.09).clamp(4.0, 12.0);
    let diag_w = (box_size * 0.012).clamp(0.7, 1.4);
    let _ = write!(
        svg,
        r##"<line x1="{:.2}" y1="{:.2}" x2="{:.2}" y2="{:.2}" stroke="#FECACA" stroke-width="{:.2}"/><line x1="{:.2}" y1="{:.2}" x2="{:.2}" y2="{:.2}" stroke="#FECACA" stroke-width="{:.2}"/>"##,
        x + inset,
        y + inset,
        x + box_size - inset,
        y + box_size - inset,
        diag_w,
        x + box_size - inset,
        y + inset,
        x + inset,
        y + box_size - inset,
        diag_w
    );

    // Broken/missing image frame icon (picture card with sun + mountain silhouette + diagonal slash)
    let cx = x + box_size * 0.5;
    let ic_w = box_size * 0.42;
    let ic_h = box_size * 0.32;
    let ic_x = cx - ic_w * 0.5;
    let ic_y = y + box_size * 0.15;
    let ic_rx = (box_size * 0.038).clamp(2.0, 5.5);
    let ic_stroke = (box_size * 0.02).clamp(1.1, 2.2);

    let _ = write!(
        svg,
        r##"<rect x="{:.2}" y="{:.2}" width="{:.2}" height="{:.2}" rx="{:.2}" fill="#FFFFFF" stroke="#DC2626" stroke-width="{:.2}"/>"##,
        ic_x, ic_y, ic_w, ic_h, ic_rx, ic_stroke
    );
    let _ = write!(
        svg,
        r##"<circle cx="{:.2}" cy="{:.2}" r="{:.2}" fill="#F87171"/>"##,
        ic_x + ic_w * 0.28,
        ic_y + ic_h * 0.33,
        ic_h * 0.13
    );
    let _ = write!(
        svg,
        r##"<polygon points="{:.2},{:.2} {:.2},{:.2} {:.2},{:.2} {:.2},{:.2} {:.2},{:.2}" fill="#FCA5A5"/>"##,
        ic_x + ic_w * 0.11,
        ic_y + ic_h * 0.85,
        ic_x + ic_w * 0.39,
        ic_y + ic_h * 0.47,
        ic_x + ic_w * 0.56,
        ic_y + ic_h * 0.70,
        ic_x + ic_w * 0.72,
        ic_y + ic_h * 0.53,
        ic_x + ic_w * 0.89,
        ic_y + ic_h * 0.85
    );
    let sx1 = ic_x - ic_w * 0.06;
    let sy1 = ic_y + ic_h * 0.96;
    let sx2 = ic_x + ic_w * 1.06;
    let sy2 = ic_y + ic_h * 0.04;
    let _ = write!(
        svg,
        r##"<line x1="{:.2}" y1="{:.2}" x2="{:.2}" y2="{:.2}" stroke="#FEF2F2" stroke-width="{:.2}" stroke-linecap="round"/><line x1="{:.2}" y1="{:.2}" x2="{:.2}" y2="{:.2}" stroke="#DC2626" stroke-width="{:.2}" stroke-linecap="round"/>"##,
        sx1,
        sy1,
        sx2,
        sy2,
        ic_stroke * 2.1,
        sx1,
        sy1,
        sx2,
        sy2,
        ic_stroke * 1.15
    );

    // High-contrast error label pill highlighting the missing link
    let (line1, line2) = missing_lines;
    let max_text_w = (box_size * 0.80).max(24.0);
    let base_pt = (box_size * 0.105).clamp(5.0, 13.0);
    let measured_max = measure_text_width_pt(line1, FontWeight::Bold, base_pt)
        .max(measure_text_width_pt(line2, FontWeight::Bold, base_pt));
    let font_pt = if measured_max > max_text_w && measured_max > 0.0 {
        (base_pt * (max_text_w / measured_max)).max(4.4)
    } else {
        base_pt
    };
    let line_h = font_pt * 1.18;
    let text_w = measure_text_width_pt(line1, FontWeight::Bold, font_pt)
        .max(measure_text_width_pt(line2, FontWeight::Bold, font_pt));
    let pill_w = (text_w + font_pt * 1.1).min(box_size * 0.88);
    let pill_h = line_h * 2.0 + font_pt * 0.52;
    let pill_x = cx - pill_w * 0.5;
    let pill_y = y + box_size * 0.56;

    let _ = write!(
        svg,
        r##"<rect x="{:.2}" y="{:.2}" width="{:.2}" height="{:.2}" rx="{:.2}" fill="#FEE2E2"/>"##,
        pill_x,
        pill_y,
        pill_w,
        pill_h,
        (font_pt * 0.45).clamp(2.5, 6.0)
    );
    let _ = write!(
        svg,
        r##"<text x="{:.2}" y="{:.2}" text-anchor="middle" font-family="Inter, 'Noto Sans CJK TC', 'Noto Sans CJK SC', 'Noto Sans CJK JP', 'Noto Sans CJK KR', 'PingFang TC', 'PingFang SC', 'Hiragino Sans', 'Microsoft JhengHei', 'Microsoft YaHei', 'Malgun Gothic', 'Droid Sans Fallback', sans-serif" font-weight="700" font-size="{:.2}" fill="#B91C1C">{}</text><text x="{:.2}" y="{:.2}" text-anchor="middle" font-family="Inter, 'Noto Sans CJK TC', 'Noto Sans CJK SC', 'Noto Sans CJK JP', 'Noto Sans CJK KR', 'PingFang TC', 'PingFang SC', 'Hiragino Sans', 'Microsoft JhengHei', 'Microsoft YaHei', 'Malgun Gothic', 'Droid Sans Fallback', sans-serif" font-weight="700" font-size="{:.2}" fill="#B91C1C">{}</text>"##,
        cx,
        pill_y + font_pt * 1.04,
        font_pt,
        xml_escape(line1),
        cx,
        pill_y + font_pt * 1.04 + line_h,
        font_pt,
        xml_escape(line2)
    );
    svg.push_str("</g>");
}

/// Renders either a crisp vector QR code (when the slot has an appropriate URL) or an error-highlighted
/// missing-image placeholder inside `(x, y, box_size, box_size)`.
fn render_qr_slot_svg(
    svg: &mut String,
    slot: &QrSlotSpec<'_>,
    x: f32,
    y: f32,
    box_size: f32,
    dark_color: &str,
) {
    let Some(code) = validated_qr_code(slot.url, slot.allow_demo_urls) else {
        render_missing_qr_placeholder_svg(svg, x, y, box_size, slot.missing_lines);
        return;
    };

    let _ = write!(
        svg,
        r##"<rect x="{:.2}" y="{:.2}" width="{:.2}" height="{:.2}" rx="{:.2}" fill="#FFFFFF" stroke="#CBD5E1" stroke-width="1"/>"##,
        x,
        y,
        box_size,
        box_size,
        (box_size * 0.06).clamp(3.0, 8.0)
    );

    let width = code.width();
    let quiet_pad = box_size * 0.085;
    let inner = (box_size - 2.0 * quiet_pad).max(10.0);
    let cell = inner / (width as f32);
    let ox = x + quiet_pad;
    let oy = y + quiet_pad;

    let mut path_d = String::with_capacity(width * width * 10);
    let colors = code.to_colors();
    for row in 0..width {
        for col in 0..width {
            if colors[row * width + col] == qrcode::Color::Dark {
                let mx = ox + (col as f32) * cell;
                let my = oy + (row as f32) * cell;
                // Overlap by 0.04pt so PDF viewers never show hairline seams between adjacent dark modules
                let sz = cell + 0.04;
                let _ = write!(
                    path_d,
                    "M{:.2} {:.2}h{:.2}v{:.2}h-{:.2}z",
                    mx, my, sz, sz, sz
                );
            }
        }
    }

    let _ = write!(
        svg,
        r#"<path d="{}" fill="{}" shape-rendering="crispEdges"/>"#,
        path_d, dark_color
    );
}

fn measure_platform_pill_dims(platform: Platform, font_pt: f32) -> (f32, f32) {
    let label = match platform {
        Platform::GoogleMaps => "Google Maps",
        Platform::Tripadvisor => "Tripadvisor",
    };
    let text_w = measure_text_width_pt(label, FontWeight::Bold, font_pt);
    let dot_r = font_pt * 0.34;
    let pad_x = font_pt * 0.7;
    let pill_h = font_pt * 1.78;
    let pill_w = pad_x * 2.0 + dot_r * 2.4 + text_w;
    (pill_w, pill_h)
}

fn render_platform_pill_svg(
    svg: &mut String,
    theme: &BrandTheme,
    x: f32,
    y: f32,
    font_pt: f32,
) -> f32 {
    let label = match theme.platform {
        Platform::GoogleMaps => "Google Maps",
        Platform::Tripadvisor => "Tripadvisor",
    };
    let dot_r = font_pt * 0.34;
    let pad_x = font_pt * 0.7;
    let (pill_w, pill_h) = measure_platform_pill_dims(theme.platform, font_pt);

    let _ = write!(
        svg,
        r#"<rect x="{:.2}" y="{:.2}" width="{:.2}" height="{:.2}" rx="{:.2}" fill="{}"/>"#,
        x,
        y,
        pill_w,
        pill_h,
        pill_h * 0.5,
        theme.accent_soft
    );
    let _ = write!(
        svg,
        r#"<circle cx="{:.2}" cy="{:.2}" r="{:.2}" fill="{}"/>"#,
        x + pad_x + dot_r,
        y + pill_h * 0.5,
        dot_r,
        theme.accent
    );
    let _ = write!(
        svg,
        r#"<text x="{:.2}" y="{:.2}" font-family="Inter, 'Noto Sans CJK TC', 'Noto Sans CJK SC', 'Noto Sans CJK JP', 'Noto Sans CJK KR', 'PingFang TC', 'PingFang SC', 'Hiragino Sans', 'Microsoft JhengHei', 'Microsoft YaHei', 'Malgun Gothic', 'Droid Sans Fallback', sans-serif" font-weight="700" font-size="{:.2}" fill="{}">{}</text>"#,
        x + pad_x + dot_r * 2.5,
        y + pill_h * 0.5 + font_pt * 0.35,
        font_pt,
        theme.accent,
        xml_escape(label)
    );
    pill_h
}

struct PreparedCard<'a> {
    review: &'a Review,
    author_lines: Vec<String>,
    date_under_name: bool,
    body_lines: Vec<String>,
    use_translation_note: bool,
    reply_lines: Vec<String>,
    date_label: String,
    card_height_pt: f32,
}

fn prepare_review_card<'a>(
    review: &'a Review,
    card_width_pt: f32,
    font_pt: f32,
    layout: &SelectionLayout,
    locale: &str,
) -> PreparedCard<'a> {
    let pad_x = (font_pt * 1.15).clamp(10.0, 20.0);
    let pad_y = (font_pt * 1.05).clamp(9.0, 18.0);
    let inner_w = (card_width_pt - 2.0 * pad_x).max(60.0);

    let (active_text, use_translation_note) = if layout.use_google_translation {
        if let Some(ref tr) = review.translated_text {
            if !tr.trim().is_empty() {
                (tr.as_str(), true)
            } else {
                (review.original_text.as_str(), false)
            }
        } else {
            (review.original_text.as_str(), false)
        }
    } else {
        (review.original_text.as_str(), false)
    };

    let body_lines = wrap_text_lines(active_text, inner_w, FontWeight::Regular, font_pt);
    let line_h = font_pt * 1.38;

    let author_font = (font_pt * 1.02).max(8.5);
    let date_font = (font_pt * 0.86).max(7.5);
    let date_label = format_calendar_date(&review.published_at, &review.raw_time_label, locale);
    let author_lines = wrap_text_lines(&review.author_name, inner_w, FontWeight::Bold, author_font);

    let min_header_gap = (font_pt * 0.65).max(6.0);
    let date_under_name = if date_label.trim().is_empty() {
        false
    } else if author_lines.len() > 1 {
        true
    } else {
        let author_w = measure_text_width_pt(&author_lines[0], FontWeight::Bold, author_font);
        let date_w = measure_text_width_pt(&date_label, FontWeight::Regular, date_font);
        author_w + min_header_gap + date_w > inner_w
    };

    // Header row(s) inside card: Author name (+ Date inline or underneath) + Stars/Bubbles
    let author_h = if date_under_name {
        (author_lines.len() as f32) * (author_font * 1.18) + date_font * 1.32
    } else if author_lines.len() > 1 {
        (author_lines.len() as f32) * (author_font * 1.18)
    } else {
        font_pt * 1.25
    };
    let stars_row_h = font_pt * 1.30;
    let header_gap = font_pt * 0.55;

    let mut total_h = pad_y * 2.0 + author_h + stars_row_h + header_gap + (body_lines.len() as f32) * line_h;

    if use_translation_note {
        total_h += font_pt * 1.35;
    }

    let mut reply_lines = Vec::new();
    if layout.show_owner_replies {
        if let Some(ref rep) = review.owner_reply_text {
            if !rep.trim().is_empty() {
                let rep_font = (font_pt * 0.88).max(7.5);
                reply_lines = wrap_text_lines(rep, inner_w - 14.0, FontWeight::Regular, rep_font);
                total_h += font_pt * 0.65 + rep_font * 1.45 + (reply_lines.len() as f32) * (rep_font * 1.32) + 10.0;
            }
        }
    }

    PreparedCard {
        review,
        author_lines,
        date_under_name,
        body_lines,
        use_translation_note,
        reply_lines,
        date_label,
        card_height_pt: total_h,
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_review_card_svg(
    svg: &mut String,
    theme: &BrandTheme,
    card: &PreparedCard<'_>,
    x: f32,
    y: f32,
    w: f32,
    font_pt: f32,
    locale: &str,
    card_idx: usize,
    is_spotlight: bool,
    show_language_flags: bool,
) {
    let strings = get_poster_strings(locale);
    let pad_x = (font_pt * 1.15).clamp(10.0, 20.0);
    let pad_y = (font_pt * 1.05).clamp(9.0, 18.0);
    let rx = if is_spotlight { 12.0 } else { 9.0 };

    let _ = write!(
        svg,
        r#"<g class="poster-review-card" data-review-id="{}" data-slot-index="{}">"#,
        card.review.id, card_idx
    );

    // Subtle offset card shadow + crisp bordered card
    let _ = write!(
        svg,
        r#"<rect x="{:.2}" y="{:.2}" width="{:.2}" height="{:.2}" rx="{:.2}" fill="{}"/>"#,
        x + 1.5,
        y + 2.0,
        w,
        card.card_height_pt,
        rx,
        theme.card_shadow
    );
    let stroke_color = if is_spotlight {
        theme.accent
    } else {
        theme.card_border
    };
    let stroke_w = if is_spotlight { 1.6 } else { 1.0 };
    let _ = write!(
        svg,
        r#"<rect x="{:.2}" y="{:.2}" width="{:.2}" height="{:.2}" rx="{:.2}" fill="{}" stroke="{}" stroke-width="{:.2}"/>"#,
        x, y, w, card.card_height_pt, rx, theme.card_bg, stroke_color, stroke_w
    );

    let mut cy = y + pad_y;
    let author_font = (font_pt * 1.02).max(8.5);
    let date_font = (font_pt * 0.86).max(7.5);

    // Row 1: Author Name (left) + Calendar Date (right, or moved under Author Name if they would overlap)
    if card.date_under_name {
        for line in &card.author_lines {
            let _ = write!(
                svg,
                r#"<text x="{:.2}" y="{:.2}" font-family="Inter, 'Noto Sans CJK TC', 'Noto Sans CJK SC', 'Noto Sans CJK JP', 'Noto Sans CJK KR', 'PingFang TC', 'PingFang SC', 'Hiragino Sans', 'Microsoft JhengHei', 'Microsoft YaHei', 'Malgun Gothic', 'Droid Sans Fallback', sans-serif" font-weight="700" font-size="{:.2}" fill="{}">{}</text>"#,
                x + pad_x,
                cy + author_font * 0.84,
                author_font,
                theme.ink,
                xml_escape(line)
            );
            cy += author_font * 1.18;
        }
        let _ = write!(
            svg,
            r#"<text x="{:.2}" y="{:.2}" font-family="Inter, 'Noto Sans CJK TC', 'Noto Sans CJK SC', 'Noto Sans CJK JP', 'Noto Sans CJK KR', 'PingFang TC', 'PingFang SC', 'Hiragino Sans', 'Microsoft JhengHei', 'Microsoft YaHei', 'Malgun Gothic', 'Droid Sans Fallback', sans-serif" font-weight="400" font-size="{:.2}" fill="{}">{}</text>"#,
            x + pad_x,
            cy + date_font * 0.84,
            date_font,
            theme.ink_faint,
            xml_escape(&card.date_label)
        );
        cy += date_font * 1.32;
    } else if card.author_lines.len() > 1 {
        for line in &card.author_lines {
            let _ = write!(
                svg,
                r#"<text x="{:.2}" y="{:.2}" font-family="Inter, 'Noto Sans CJK TC', 'Noto Sans CJK SC', 'Noto Sans CJK JP', 'Noto Sans CJK KR', 'PingFang TC', 'PingFang SC', 'Hiragino Sans', 'Microsoft JhengHei', 'Microsoft YaHei', 'Malgun Gothic', 'Droid Sans Fallback', sans-serif" font-weight="700" font-size="{:.2}" fill="{}">{}</text>"#,
                x + pad_x,
                cy + author_font * 0.84,
                author_font,
                theme.ink,
                xml_escape(line)
            );
            cy += author_font * 1.18;
        }
    } else {
        let _ = write!(
            svg,
            r#"<text x="{:.2}" y="{:.2}" font-family="Inter, 'Noto Sans CJK TC', 'Noto Sans CJK SC', 'Noto Sans CJK JP', 'Noto Sans CJK KR', 'PingFang TC', 'PingFang SC', 'Hiragino Sans', 'Microsoft JhengHei', 'Microsoft YaHei', 'Malgun Gothic', 'Droid Sans Fallback', sans-serif" font-weight="700" font-size="{:.2}" fill="{}">{}</text>"#,
            x + pad_x,
            cy + author_font * 0.84,
            author_font,
            theme.ink,
            xml_escape(&card.author_lines[0])
        );
        if !card.date_label.trim().is_empty() {
            let _ = write!(
                svg,
                r#"<text x="{:.2}" y="{:.2}" text-anchor="end" font-family="Inter, 'Noto Sans CJK TC', 'Noto Sans CJK SC', 'Noto Sans CJK JP', 'Noto Sans CJK KR', 'PingFang TC', 'PingFang SC', 'Hiragino Sans', 'Microsoft JhengHei', 'Microsoft YaHei', 'Malgun Gothic', 'Droid Sans Fallback', sans-serif" font-weight="400" font-size="{:.2}" fill="{}">{}</text>"#,
                x + w - pad_x,
                cy + author_font * 0.84,
                date_font,
                theme.ink_faint,
                xml_escape(&card.date_label)
            );
        }
        cy += font_pt * 1.25;
    }

    // Row 2: Rating Stars or Bubbles (left) + Tiny Vector Language Flag (right)
    let icon_sz = (font_pt * 1.08).clamp(9.0, 17.0);
    render_rating_icons_svg(
        svg,
        theme,
        x + pad_x,
        cy + 1.0,
        icon_sz,
        card.review.rating,
        &format!("rc{}", card_idx),
    );
    if show_language_flags && !card.review.detected_lang.trim().is_empty() {
        let flag_w = (font_pt * 1.12).clamp(10.0, 15.0);
        let flag_h = flag_w * (12.0 / 18.0);
        let flag_x = x + w - pad_x - flag_w;
        let flag_y = cy + 1.0 + (icon_sz - flag_h) * 0.5;
        render_language_flag_svg(
            svg,
            &card.review.detected_lang,
            flag_x,
            flag_y,
            flag_w,
            &format!("flg_c{}", card_idx),
        );
    }
    cy += font_pt * 1.30 + font_pt * 0.55;

    // Row 3: Full Verbatim Review Lines (NEVER truncated!)
    let line_h = font_pt * 1.38;
    for line in &card.body_lines {
        if !line.is_empty() {
            let _ = write!(
                svg,
                r#"<text x="{:.2}" y="{:.2}" font-family="Inter, 'Noto Sans CJK TC', 'Noto Sans CJK SC', 'Noto Sans CJK JP', 'Noto Sans CJK KR', 'PingFang TC', 'PingFang SC', 'Hiragino Sans', 'Microsoft JhengHei', 'Microsoft YaHei', 'Malgun Gothic', 'Droid Sans Fallback', sans-serif" font-weight="400" font-size="{:.2}" fill="{}">{}</text>"#,
                x + pad_x,
                cy + font_pt * 0.85,
                font_pt,
                theme.ink,
                xml_escape(line)
            );
        }
        cy += line_h;
    }

    // Optional Google-translation attribution
    if card.use_translation_note {
        let note_font = (font_pt * 0.80).max(7.0);
        let _ = write!(
            svg,
            r#"<text x="{:.2}" y="{:.2}" font-family="Inter, 'Noto Sans CJK TC', 'Noto Sans CJK SC', 'Noto Sans CJK JP', 'Noto Sans CJK KR', 'PingFang TC', 'PingFang SC', 'Hiragino Sans', 'Microsoft JhengHei', 'Microsoft YaHei', 'Malgun Gothic', 'Droid Sans Fallback', sans-serif" font-weight="600" font-size="{:.2}" fill="{}">[{}]</text>"#,
            x + pad_x,
            cy + note_font * 0.95,
            note_font,
            theme.ink_faint,
            xml_escape(strings.translated_by_google)
        );
        cy += font_pt * 1.35;
    }

    // Optional authentic Owner Reply block
    if !card.reply_lines.is_empty() {
        cy += font_pt * 0.45;
        let rep_font = (font_pt * 0.88).max(7.5);
        let rep_line_h = rep_font * 1.32;
        let box_h = rep_font * 1.45 + (card.reply_lines.len() as f32) * rep_line_h + 10.0;
        let _ = write!(
            svg,
            r#"<rect x="{:.2}" y="{:.2}" width="{:.2}" height="{:.2}" rx="6" fill="{}"/>"#,
            x + pad_x,
            cy,
            w - 2.0 * pad_x,
            box_h,
            theme.reply_bg
        );
        let _ = write!(
            svg,
            r#"<rect x="{:.2}" y="{:.2}" width="3" height="{:.2}" rx="1.5" fill="{}"/>"#,
            x + pad_x,
            cy,
            box_h,
            theme.accent
        );
        let mut ry = cy + 6.0;
        let _ = write!(
            svg,
            r#"<text x="{:.2}" y="{:.2}" font-family="Inter, 'Noto Sans CJK TC', 'Noto Sans CJK SC', 'Noto Sans CJK JP', 'Noto Sans CJK KR', 'PingFang TC', 'PingFang SC', 'Hiragino Sans', 'Microsoft JhengHei', 'Microsoft YaHei', 'Malgun Gothic', 'Droid Sans Fallback', sans-serif" font-weight="700" font-size="{:.2}" fill="{}">{}</text>"#,
            x + pad_x + 9.0,
            ry + rep_font * 0.85,
            rep_font * 0.94,
            theme.ink_muted,
            xml_escape(strings.owner_reply_label)
        );
        ry += rep_font * 1.40;
        for rline in &card.reply_lines {
            let _ = write!(
                svg,
                r#"<text x="{:.2}" y="{:.2}" font-family="Inter, 'Noto Sans CJK TC', 'Noto Sans CJK SC', 'Noto Sans CJK JP', 'Noto Sans CJK KR', 'PingFang TC', 'PingFang SC', 'Hiragino Sans', 'Microsoft JhengHei', 'Microsoft YaHei', 'Malgun Gothic', 'Droid Sans Fallback', sans-serif" font-weight="400" font-size="{:.2}" fill="{}">{}</text>"#,
                x + pad_x + 9.0,
                ry + rep_font * 0.85,
                rep_font,
                theme.ink_muted,
                xml_escape(rline)
            );
            ry += rep_line_h;
        }
    }

    svg.push_str("</g>");
}

struct PlacedCard<'a> {
    card: PreparedCard<'a>,
    col: usize,
    y_offset: f32,
    width: f32,
    is_spotlight: bool,
}

struct GridAttempt<'a> {
    columns: usize,
    font_pt: f32,
    used_height_pt: f32,
    placements: Vec<PlacedCard<'a>>,
    embedded_store_card_h: f32,
}

struct QrSlotSpec<'a> {
    kind: &'static str, // "qr_url" | "read_qr_url"
    label: &'a str,
    url: &'a str,
    allow_demo_urls: bool,
    missing_lines: (&'static str, &'static str),
}

fn active_qr_slots<'a>(
    profile: &'a StoreProfile,
    locale: &str,
    show_leave_qr: bool,
    show_read_qr: bool,
) -> Vec<QrSlotSpec<'a>> {
    let strings = get_poster_strings(locale);
    let allow_demo_urls = profile.mode != "live";
    let missing_lines = (strings.missing_qr_line1, strings.missing_qr_line2);
    let mut out = Vec::with_capacity(2);
    if show_leave_qr {
        out.push(QrSlotSpec {
            kind: "qr_url",
            label: strings.scan_title,
            url: &profile.review_qr_url,
            allow_demo_urls,
            missing_lines,
        });
    }
    if show_read_qr {
        out.push(QrSlotSpec {
            kind: "read_qr_url",
            label: strings.read_reviews_title,
            url: &profile.read_reviews_qr_url,
            allow_demo_urls,
            missing_lines,
        });
    }
    out
}

fn fit_qr_label_lines(label: &str, max_w: f32, base_pt: f32, min_pt: f32) -> (f32, Vec<String>) {
    let safe_w = max_w.max(40.0);
    let w = measure_text_width_pt(label, FontWeight::Bold, base_pt);
    if w <= safe_w {
        return (base_pt, vec![label.to_string()]);
    }
    let scaled_pt = base_pt * (safe_w / w);
    if scaled_pt >= min_pt {
        return (scaled_pt, vec![label.to_string()]);
    }
    let wrap_pt = min_pt.max(base_pt * 0.86);
    let lines: Vec<String> = wrap_text_lines(label, safe_w, FontWeight::Bold, wrap_pt)
        .into_iter()
        .take(2)
        .collect();
    (wrap_pt, lines)
}

struct StoreInfoBlockMetrics {
    avail_w: f32,
    pill_pt: f32,
    pill_w: f32,
    pill_h: f32,
    sup_gap: f32,
    sup_pt: f32,
    sup_line_h: f32,
    sup_lines: Vec<String>,
    sup_beside_pill: bool,
    eyebrow_h: f32,
    eyebrow_title_gap: f32,
    title_pt: f32,
    title_line_h: f32,
    title_lines: Vec<String>,
    title_sub_gap: f32,
    sub_pt: f32,
    sub_line_h: f32,
    sub_lines: Vec<String>,
    total_h: f32,
}

#[allow(clippy::too_many_arguments)]
fn measure_store_info_block(
    profile: &StoreProfile,
    platform: Platform,
    avail_w: f32,
    pill_pt: f32,
    sup_pt: f32,
    base_title_pt: f32,
    sub_pt: f32,
    max_title_lines: usize,
) -> StoreInfoBlockMetrics {
    let safe_w = avail_w.max(90.0);
    let (pill_w, pill_h) = measure_platform_pill_dims(platform, pill_pt);
    let sup_gap = 8.0f32;
    let sup_line_h = sup_pt * 1.24;
    let sup_trimmed = profile.store_subtitle.trim();

    let right_avail = safe_w - pill_w - sup_gap;
    let (sup_beside_pill, sup_lines, eyebrow_h) = if sup_trimmed.is_empty() {
        (true, Vec::new(), pill_h)
    } else if right_avail >= 68.0 {
        let lines: Vec<String> = wrap_text_lines(sup_trimmed, right_avail, FontWeight::Regular, sup_pt)
            .into_iter()
            .take(3)
            .collect();
        let text_h = (lines.len() as f32) * sup_line_h;
        (true, lines, pill_h.max(text_h))
    } else {
        // Ultra-narrow column fallback: stack underneath platform pill if > right_avail
        let lines: Vec<String> = wrap_text_lines(sup_trimmed, safe_w, FontWeight::Regular, sup_pt)
            .into_iter()
            .take(3)
            .collect();
        let h = pill_h + 3.0 + (lines.len() as f32) * sup_line_h;
        (false, lines, h)
    };

    let sub_trimmed = profile.store_subscript.trim();
    let has_subscript = !sub_trimmed.is_empty();

    // Smart space reuse: when subscript is empty and title fits comfortably on 1 line, give title a subtle boost
    let boosted_pt = base_title_pt * 1.06;
    let title_pt = if !has_subscript
        && wrap_text_lines(&profile.store_name, safe_w, FontWeight::Bold, boosted_pt).len() == 1
    {
        boosted_pt
    } else {
        base_title_pt
    };

    let title_lines: Vec<String> = wrap_text_lines(&profile.store_name, safe_w, FontWeight::Bold, title_pt)
        .into_iter()
        .take(max_title_lines.max(1))
        .collect();
    let title_line_h = title_pt * 1.16;
    let title_h = (title_lines.len() as f32) * title_line_h;
    let eyebrow_title_gap = (title_pt * 0.26).clamp(3.5, 7.0);

    let sub_line_h = sub_pt * 1.26;
    let (title_sub_gap, sub_lines, sub_h) = if has_subscript {
        let gap = (sub_pt * 0.32).clamp(2.5, 5.0);
        let lines: Vec<String> = wrap_text_lines(sub_trimmed, safe_w, FontWeight::Regular, sub_pt)
            .into_iter()
            .take(4)
            .collect();
        let h = gap + (lines.len() as f32) * sub_line_h;
        (gap, lines, h)
    } else {
        (0.0, Vec::new(), 0.0)
    };

    let total_h = eyebrow_h + eyebrow_title_gap + title_h + sub_h;

    StoreInfoBlockMetrics {
        avail_w: safe_w,
        pill_pt,
        pill_w,
        pill_h,
        sup_gap,
        sup_pt,
        sup_line_h,
        sup_lines,
        sup_beside_pill,
        eyebrow_h,
        eyebrow_title_gap,
        title_pt,
        title_line_h,
        title_lines,
        title_sub_gap,
        sub_pt,
        sub_line_h,
        sub_lines,
        total_h,
    }
}

fn draw_store_info_block_svg(
    svg: &mut String,
    theme: &BrandTheme,
    m: &StoreInfoBlockMetrics,
    x: f32,
    y: f32,
) -> PosterEditHotspot {
    // Row 1: Platform Pill + Superscript (always right of the platform logo pill!)
    let _ = render_platform_pill_svg(svg, theme, x, y, m.pill_pt);
    if !m.sup_lines.is_empty() {
        if m.sup_beside_pill {
            let sx = x + m.pill_w + m.sup_gap;
            if m.sup_lines.len() == 1 {
                let sy = y + m.pill_h * 0.5 + m.sup_pt * 0.34;
                let _ = write!(
                    svg,
                    r#"<text x="{:.2}" y="{:.2}" font-family="Inter, 'Noto Sans CJK TC', 'Noto Sans CJK SC', 'Noto Sans CJK JP', 'Noto Sans CJK KR', 'PingFang TC', 'PingFang SC', 'Hiragino Sans', 'Microsoft JhengHei', 'Microsoft YaHei', 'Malgun Gothic', 'Droid Sans Fallback', sans-serif" font-weight="500" font-size="{:.2}" fill="{}">{}</text>"#,
                    sx,
                    sy,
                    m.sup_pt,
                    theme.ink_muted,
                    xml_escape(&m.sup_lines[0])
                );
            } else {
                let text_total_h = (m.sup_lines.len() as f32) * m.sup_line_h;
                let mut sy = y + ((m.eyebrow_h - text_total_h) * 0.5).max(0.0);
                for line in &m.sup_lines {
                    let _ = write!(
                        svg,
                        r#"<text x="{:.2}" y="{:.2}" font-family="Inter, 'Noto Sans CJK TC', 'Noto Sans CJK SC', 'Noto Sans CJK JP', 'Noto Sans CJK KR', 'PingFang TC', 'PingFang SC', 'Hiragino Sans', 'Microsoft JhengHei', 'Microsoft YaHei', 'Malgun Gothic', 'Droid Sans Fallback', sans-serif" font-weight="500" font-size="{:.2}" fill="{}">{}</text>"#,
                        sx,
                        sy + m.sup_pt * 0.86,
                        m.sup_pt,
                        theme.ink_muted,
                        xml_escape(line)
                    );
                    sy += m.sup_line_h;
                }
            }
        } else {
            let mut sy = y + m.pill_h + 3.0;
            for line in &m.sup_lines {
                let _ = write!(
                    svg,
                    r#"<text x="{:.2}" y="{:.2}" font-family="Inter, 'Noto Sans CJK TC', 'Noto Sans CJK SC', 'Noto Sans CJK JP', 'Noto Sans CJK KR', 'PingFang TC', 'PingFang SC', 'Hiragino Sans', 'Microsoft JhengHei', 'Microsoft YaHei', 'Malgun Gothic', 'Droid Sans Fallback', sans-serif" font-weight="500" font-size="{:.2}" fill="{}">{}</text>"#,
                    x,
                    sy + m.sup_pt * 0.86,
                    m.sup_pt,
                    theme.ink_muted,
                    xml_escape(line)
                );
                sy += m.sup_line_h;
            }
        }
    }

    // Row 2: Store Title
    let mut cy = y + m.eyebrow_h + m.eyebrow_title_gap;
    for tl in &m.title_lines {
        let _ = write!(
            svg,
            r#"<text x="{:.2}" y="{:.2}" font-family="Inter, 'Noto Sans CJK TC', 'Noto Sans CJK SC', 'Noto Sans CJK JP', 'Noto Sans CJK KR', 'PingFang TC', 'PingFang SC', 'Hiragino Sans', 'Microsoft JhengHei', 'Microsoft YaHei', 'Malgun Gothic', 'Droid Sans Fallback', sans-serif" font-weight="700" font-size="{:.2}" fill="{}">{}</text>"#,
            x,
            cy + m.title_pt * 0.84,
            m.title_pt,
            theme.ink,
            xml_escape(tl)
        );
        cy += m.title_line_h;
    }

    // Row 3: Optional Subscript (reclaims space completely when empty; wraps cleanly if multi-line)
    if !m.sub_lines.is_empty() {
        cy += m.title_sub_gap;
        for sl in &m.sub_lines {
            let _ = write!(
                svg,
                r#"<text x="{:.2}" y="{:.2}" font-family="Inter, 'Noto Sans CJK TC', 'Noto Sans CJK SC', 'Noto Sans CJK JP', 'Noto Sans CJK KR', 'PingFang TC', 'PingFang SC', 'Hiragino Sans', 'Microsoft JhengHei', 'Microsoft YaHei', 'Malgun Gothic', 'Droid Sans Fallback', sans-serif" font-weight="400" font-size="{:.2}" fill="{}">{}</text>"#,
                x,
                cy + m.sub_pt * 0.85,
                m.sub_pt,
                theme.ink_muted,
                xml_escape(sl)
            );
            cy += m.sub_line_h;
        }
    }

    PosterEditHotspot {
        kind: "store_info".to_string(),
        x_pt: x - 4.0,
        y_pt: y - 3.0,
        width_pt: m.avail_w + 8.0,
        height_pt: m.total_h + 6.0,
    }
}

struct CompactSidebarMetrics {
    pad: f32,
    inner_w: f32,
    info_block: StoreInfoBlockMetrics,
    big_num_pt: f32,
    icon_sz: f32,
    based_pt: f32,
    based_lines: Vec<String>,
    inline_stars: bool,
    num_w: f32,
    score_box_h: f32,
    show_leave_qr: bool,
    show_read_qr: bool,
    qr_side_by_side: bool,
    qr_pair_gap: f32,
    qr_label_pt: f32,
    qr_label_lines: Vec<Vec<String>>,
    qr_label_h: f32,
    qr_sz: f32,
    total_h: f32,
}

fn measure_compact_sidebar_card(
    profile: &StoreProfile,
    platform: Platform,
    locale: &str,
    card_w: f32,
    h_scale: f32,
    show_leave_qr: bool,
    show_read_qr: bool,
) -> CompactSidebarMetrics {
    let pad = 13.0f32;
    let inner_w = (card_w - 2.0 * pad).max(90.0);

    let pill_pt = (8.0 * h_scale).clamp(7.2, 9.4);
    let sup_pt = (8.2 * h_scale).clamp(7.4, 9.6);
    let title_pt = (13.8 * h_scale).clamp(11.5, 18.0);
    let sub_pt = (8.4 * h_scale).clamp(7.5, 10.0);
    let info_block = measure_store_info_block(
        profile, platform, inner_w, pill_pt, sup_pt, title_pt, sub_pt, 3,
    );

    let big_num_pt = (21.5 * h_scale).clamp(17.5, 28.0);
    let icon_sz = (11.0 * h_scale).clamp(9.2, 14.0);
    let based_pt = (7.9 * h_scale).clamp(7.2, 9.4);
    let score_text = format!("{:.1}", profile.overall_rating);
    let num_w = measure_text_width_pt(&score_text, FontWeight::Bold, big_num_pt);
    let stars_w = 5.0 * icon_sz + 4.0 * (icon_sz * 0.22);
    let box_inner_w = (inner_w - 18.0).max(70.0);
    let inline_stars = num_w + 8.0 + stars_w <= box_inner_w;

    let based_str = format_based_on_reviews(profile.total_review_count, platform, locale);
    let based_lines = wrap_text_lines(&based_str, box_inner_w, FontWeight::SemiBold, based_pt);

    let top_row_h = if inline_stars {
        big_num_pt.max(icon_sz)
    } else {
        big_num_pt + 4.0 + icon_sz
    };
    let score_box_h = 8.0 + top_row_h + 5.0 + (based_lines.len() as f32) * (based_pt * 1.28) + 8.0;

    let mut total_h = 24.0 + info_block.total_h + 9.0 + score_box_h;

    let slots = active_qr_slots(profile, locale, show_leave_qr, show_read_qr);
    let mut qr_side_by_side = false;
    let qr_pair_gap = 8.0f32;
    let mut qr_label_pt = 0.0f32;
    let mut qr_label_lines: Vec<Vec<String>> = Vec::new();
    let mut qr_label_h = 0.0f32;
    let mut qr_sz = 0.0f32;

    if slots.len() == 1 {
        let base_pt = (9.2 * h_scale).clamp(8.0, 11.0);
        let (pt, lines) = fit_qr_label_lines(slots[0].label, inner_w, base_pt, 7.2);
        let lh = (lines.len() as f32) * (pt * 1.16);
        let q_sz = (inner_w * 0.62).clamp(64.0, 112.0);
        qr_label_pt = pt;
        qr_label_lines.push(lines);
        qr_label_h = lh;
        qr_sz = q_sz;
        total_h += 12.0 + lh + 5.0 + q_sz + 13.0;
    } else if slots.len() == 2 {
        if inner_w >= 142.0 {
            qr_side_by_side = true;
            let slot_w = (inner_w - qr_pair_gap) * 0.5;
            let base_pt = (8.1 * h_scale).clamp(7.0, 9.5);
            let (pt0, lines0) = fit_qr_label_lines(slots[0].label, slot_w, base_pt, 6.5);
            let (pt1, lines1) = fit_qr_label_lines(slots[1].label, slot_w, base_pt, 6.5);
            let used_pt = pt0.min(pt1);
            let max_lines = lines0.len().max(lines1.len());
            let lh = (max_lines as f32) * (used_pt * 1.16);
            let q_sz = (slot_w * 0.90).clamp(54.0, 96.0);
            qr_label_pt = used_pt;
            qr_label_lines.push(lines0);
            qr_label_lines.push(lines1);
            qr_label_h = lh;
            qr_sz = q_sz;
            total_h += 12.0 + lh + 4.5 + q_sz + 13.0;
        } else {
            qr_side_by_side = false;
            let base_pt = (8.5 * h_scale).clamp(7.2, 10.0);
            let (pt0, lines0) = fit_qr_label_lines(slots[0].label, inner_w, base_pt, 6.8);
            let (pt1, lines1) = fit_qr_label_lines(slots[1].label, inner_w, base_pt, 6.8);
            let used_pt = pt0.min(pt1);
            let q_sz = (inner_w * 0.58).clamp(56.0, 86.0);
            let lh0 = (lines0.len() as f32) * (used_pt * 1.16);
            let lh1 = (lines1.len() as f32) * (used_pt * 1.16);
            qr_label_pt = used_pt;
            qr_label_lines.push(lines0);
            qr_label_lines.push(lines1);
            qr_label_h = lh0.max(lh1);
            qr_sz = q_sz;
            total_h += 12.0 + lh0 + 4.5 + q_sz + 10.0 + lh1 + 4.5 + q_sz + 13.0;
        }
    } else {
        total_h += 12.0;
    }

    CompactSidebarMetrics {
        pad,
        inner_w,
        info_block,
        big_num_pt,
        icon_sz,
        based_pt,
        based_lines,
        inline_stars,
        num_w,
        score_box_h,
        show_leave_qr,
        show_read_qr,
        qr_side_by_side,
        qr_pair_gap,
        qr_label_pt,
        qr_label_lines,
        qr_label_h,
        qr_sz,
        total_h,
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_compact_sidebar_card_svg(
    svg: &mut String,
    theme: &BrandTheme,
    profile: &StoreProfile,
    platform: Platform,
    locale: &str,
    x: f32,
    y: f32,
    card_w: f32,
    h_scale: f32,
    show_leave_qr: bool,
    show_read_qr: bool,
) -> (f32, Vec<PosterEditHotspot>) {
    let m = measure_compact_sidebar_card(
        profile,
        platform,
        locale,
        card_w,
        h_scale,
        show_leave_qr,
        show_read_qr,
    );
    let mut hotspots = Vec::new();

    // Subtle shadow + crisp branded store card
    let _ = write!(
        svg,
        r#"<rect x="{:.2}" y="{:.2}" width="{:.2}" height="{:.2}" rx="12" fill="{}"/>"#,
        x + 1.5,
        y + 2.0,
        card_w,
        m.total_h,
        theme.card_shadow
    );
    let _ = write!(
        svg,
        r#"<rect x="{:.2}" y="{:.2}" width="{:.2}" height="{:.2}" rx="12" fill="{}" stroke="{}" stroke-width="1.3"/>"#,
        x, y, card_w, m.total_h, theme.header_bg, theme.header_border
    );
    let _ = write!(
        svg,
        r#"<rect x="{:.2}" y="{:.2}" width="{:.2}" height="5" rx="2.5" fill="{}"/>"#,
        x + m.pad,
        y + 11.0,
        m.inner_w,
        theme.accent
    );

    let mut cy = y + 24.0;
    hotspots.push(draw_store_info_block_svg(
        svg,
        theme,
        &m.info_block,
        x + m.pad,
        cy,
    ));
    cy += m.info_block.total_h + 9.0;
    let box_x = x + m.pad;
    let _ = write!(
        svg,
        r#"<rect x="{:.2}" y="{:.2}" width="{:.2}" height="{:.2}" rx="8" fill="{}"/>"#,
        box_x, cy, m.inner_w, m.score_box_h, theme.accent_soft
    );

    let mut by = cy + 8.0;
    let _ = write!(
        svg,
        r#"<text x="{:.2}" y="{:.2}" font-family="Inter, 'Noto Sans CJK TC', 'Noto Sans CJK SC', 'Noto Sans CJK JP', 'Noto Sans CJK KR', 'PingFang TC', 'PingFang SC', 'Hiragino Sans', 'Microsoft JhengHei', 'Microsoft YaHei', 'Malgun Gothic', 'Droid Sans Fallback', sans-serif" font-weight="700" font-size="{:.2}" fill="{}">{:.1}</text>"#,
        box_x + 9.0,
        by + m.big_num_pt * 0.82,
        m.big_num_pt,
        theme.ink,
        profile.overall_rating
    );

    if m.inline_stars {
        let stars_y = by + (m.big_num_pt - m.icon_sz) * 0.5;
        render_rating_icons_svg(
            svg,
            theme,
            box_x + 9.0 + m.num_w + 7.0,
            stars_y,
            m.icon_sz,
            profile.overall_rating,
            "hdr_sbc",
        );
        by += m.big_num_pt.max(m.icon_sz) + 5.0;
    } else {
        by += m.big_num_pt + 4.0;
        render_rating_icons_svg(
            svg,
            theme,
            box_x + 9.0,
            by,
            m.icon_sz,
            profile.overall_rating,
            "hdr_sbc",
        );
        by += m.icon_sz + 5.0;
    }

    for bl in &m.based_lines {
        let _ = write!(
            svg,
            r#"<text x="{:.2}" y="{:.2}" font-family="Inter, 'Noto Sans CJK TC', 'Noto Sans CJK SC', 'Noto Sans CJK JP', 'Noto Sans CJK KR', 'PingFang TC', 'PingFang SC', 'Hiragino Sans', 'Microsoft JhengHei', 'Microsoft YaHei', 'Malgun Gothic', 'Droid Sans Fallback', sans-serif" font-weight="600" font-size="{:.2}" fill="{}">{}</text>"#,
            box_x + 9.0,
            by + m.based_pt * 0.85,
            m.based_pt,
            theme.ink_muted,
            xml_escape(bl)
        );
        by += m.based_pt * 1.28;
    }

    let slots = active_qr_slots(profile, locale, m.show_leave_qr, m.show_read_qr);
    if slots.len() == 1 {
        let slot = &slots[0];
        let qr_section_y = cy + m.score_box_h + 12.0;
        let line_h = m.qr_label_pt * 1.16;
        let lines = &m.qr_label_lines[0];
        let mut ly = qr_section_y;
        for line in lines {
            let _ = write!(
                svg,
                r#"<text x="{:.2}" y="{:.2}" text-anchor="middle" font-family="Inter, 'Noto Sans CJK TC', 'Noto Sans CJK SC', 'Noto Sans CJK JP', 'Noto Sans CJK KR', 'PingFang TC', 'PingFang SC', 'Hiragino Sans', 'Microsoft JhengHei', 'Microsoft YaHei', 'Malgun Gothic', 'Droid Sans Fallback', sans-serif" font-weight="700" font-size="{:.2}" fill="{}">{}</text>"#,
                x + card_w * 0.5,
                ly + m.qr_label_pt * 0.85,
                m.qr_label_pt,
                theme.ink,
                xml_escape(line)
            );
            ly += line_h;
        }
        let qr_x = x + (card_w - m.qr_sz) * 0.5;
        let qr_y = qr_section_y + m.qr_label_h + 5.0;
        render_qr_slot_svg(svg, slot, qr_x, qr_y, m.qr_sz, theme.ink);
        hotspots.push(PosterEditHotspot {
            kind: slot.kind.to_string(),
            x_pt: x + m.pad - 3.0,
            y_pt: qr_section_y - 3.0,
            width_pt: m.inner_w + 6.0,
            height_pt: (m.qr_label_h + 5.0 + m.qr_sz) + 6.0,
        });
    } else if slots.len() == 2 {
        let qr_section_y = cy + m.score_box_h + 12.0;
        let line_h = m.qr_label_pt * 1.16;
        if m.qr_side_by_side {
            let slot_w = (m.inner_w - m.qr_pair_gap) * 0.5;
            let qr_y = qr_section_y + m.qr_label_h + 4.5;
            // Subtle vertical divider between the two QR codes
            let div_x = x + m.pad + slot_w + m.qr_pair_gap * 0.5;
            let _ = write!(
                svg,
                r#"<line x1="{:.2}" y1="{:.2}" x2="{:.2}" y2="{:.2}" stroke="{}" stroke-width="0.8"/>"#,
                div_x,
                qr_section_y + 2.0,
                div_x,
                qr_y + m.qr_sz - 2.0,
                theme.header_border
            );
            for (idx, slot) in slots.iter().enumerate() {
                let slot_x = x + m.pad + (idx as f32) * (slot_w + m.qr_pair_gap);
                let slot_cx = slot_x + slot_w * 0.5;
                let lines = &m.qr_label_lines[idx];
                let this_h = (lines.len() as f32) * line_h;
                // Bottom-align labels directly above the aligned QR squares
                let mut ly = qr_section_y + (m.qr_label_h - this_h);
                for line in lines {
                    let _ = write!(
                        svg,
                        r#"<text x="{:.2}" y="{:.2}" text-anchor="middle" font-family="Inter, 'Noto Sans CJK TC', 'Noto Sans CJK SC', 'Noto Sans CJK JP', 'Noto Sans CJK KR', 'PingFang TC', 'PingFang SC', 'Hiragino Sans', 'Microsoft JhengHei', 'Microsoft YaHei', 'Malgun Gothic', 'Droid Sans Fallback', sans-serif" font-weight="700" font-size="{:.2}" fill="{}">{}</text>"#,
                        slot_cx,
                        ly + m.qr_label_pt * 0.85,
                        m.qr_label_pt,
                        theme.ink,
                        xml_escape(line)
                    );
                    ly += line_h;
                }
                let qr_x = slot_cx - m.qr_sz * 0.5;
                render_qr_slot_svg(svg, slot, qr_x, qr_y, m.qr_sz, theme.ink);
                hotspots.push(PosterEditHotspot {
                    kind: slot.kind.to_string(),
                    x_pt: slot_x - 2.0,
                    y_pt: qr_section_y - 3.0,
                    width_pt: slot_w + 4.0,
                    height_pt: (m.qr_label_h + 4.5 + m.qr_sz) + 6.0,
                });
            }
        } else {
            let mut qy_cursor = qr_section_y;
            for (idx, slot) in slots.iter().enumerate() {
                let lines = &m.qr_label_lines[idx];
                let block_top = qy_cursor;
                let lh = (lines.len() as f32) * line_h;
                for line in lines {
                    let _ = write!(
                        svg,
                        r#"<text x="{:.2}" y="{:.2}" text-anchor="middle" font-family="Inter, 'Noto Sans CJK TC', 'Noto Sans CJK SC', 'Noto Sans CJK JP', 'Noto Sans CJK KR', 'PingFang TC', 'PingFang SC', 'Hiragino Sans', 'Microsoft JhengHei', 'Microsoft YaHei', 'Malgun Gothic', 'Droid Sans Fallback', sans-serif" font-weight="700" font-size="{:.2}" fill="{}">{}</text>"#,
                        x + card_w * 0.5,
                        qy_cursor + m.qr_label_pt * 0.85,
                        m.qr_label_pt,
                        theme.ink,
                        xml_escape(line)
                    );
                    qy_cursor += line_h;
                }
                let qr_x = x + (card_w - m.qr_sz) * 0.5;
                let qr_y = block_top + lh + 4.5;
                render_qr_slot_svg(svg, slot, qr_x, qr_y, m.qr_sz, theme.ink);
                hotspots.push(PosterEditHotspot {
                    kind: slot.kind.to_string(),
                    x_pt: x + m.pad - 3.0,
                    y_pt: block_top - 3.0,
                    width_pt: m.inner_w + 6.0,
                    height_pt: (lh + 4.5 + m.qr_sz) + 6.0,
                });
                qy_cursor = qr_y + m.qr_sz + 10.0;
            }
        }
    }

    (m.total_h, hotspots)
}

/// Computes the exact masonry/spotlight card placement and total vertical height in `pt`
/// for a given `(columns, font_pt)` inside `(area_width_pt)`.
/// When `first_col_reserved_h > 0.0`, column 0 reserves that height at the top for an embedded
/// compact store header card, letting reviews flow beside and underneath it.
#[allow(clippy::too_many_arguments)]
fn simulate_cards_placement<'a>(
    reviews: &'a [Review],
    area_width_pt: f32,
    columns: usize,
    font_pt: f32,
    gap_pt: f32,
    spotlight_first: bool,
    first_col_reserved_h: f32,
    layout: &SelectionLayout,
    locale: &str,
) -> GridAttempt<'a> {
    if reviews.is_empty() {
        return GridAttempt {
            columns: 1,
            font_pt,
            used_height_pt: first_col_reserved_h,
            placements: Vec::new(),
            embedded_store_card_h: first_col_reserved_h,
        };
    }

    let cols = columns.max(1);
    let mut placements = Vec::with_capacity(reviews.len());
    let mut start_y = 0.0f32;
    let mut slice_start = 0usize;

    if spotlight_first && !reviews.is_empty() {
        let hero_font = (font_pt * 1.14).min(21.0);
        let hero_card = prepare_review_card(&reviews[0], area_width_pt, hero_font, layout, locale);
        let h = hero_card.card_height_pt;
        placements.push(PlacedCard {
            card: hero_card,
            col: 0,
            y_offset: 0.0,
            width: area_width_pt,
            is_spotlight: true,
        });
        start_y = h + gap_pt;
        slice_start = 1;
    }

    let rem = &reviews[slice_start..];
    if rem.is_empty() {
        return GridAttempt {
            columns: cols,
            font_pt,
            used_height_pt: (start_y - gap_pt).max(first_col_reserved_h),
            placements,
            embedded_store_card_h: first_col_reserved_h,
        };
    }

    let max_useful_cols = if first_col_reserved_h > 0.0 {
        rem.len() + 1
    } else {
        rem.len()
    };
    let eff_cols = cols.min(max_useful_cols).max(1);
    let col_w = (area_width_pt - ((eff_cols - 1) as f32) * gap_pt) / (eff_cols as f32);
    let mut col_heights = vec![start_y; eff_cols];
    if first_col_reserved_h > 0.0 {
        col_heights[0] = start_y + first_col_reserved_h + gap_pt;
    }

    for rev in rem {
        // Place next review into the currently shortest column (keeps reading order natural left-to-right at top)
        let mut best_col = 0usize;
        for c in 1..eff_cols {
            if col_heights[c] + 1.0 < col_heights[best_col] {
                best_col = c;
            }
        }
        let prepared = prepare_review_card(rev, col_w, font_pt, layout, locale);
        let y_pos = col_heights[best_col];
        col_heights[best_col] += prepared.card_height_pt + gap_pt;
        placements.push(PlacedCard {
            card: prepared,
            col: best_col,
            y_offset: y_pos,
            width: col_w,
            is_spotlight: false,
        });
    }

    let max_h = col_heights
        .into_iter()
        .fold(0.0f32, f32::max);
    let used_h = (max_h - gap_pt).max(0.0);

    GridAttempt {
        columns: eff_cols,
        font_pt,
        used_height_pt: used_h,
        placements,
        embedded_store_card_h: first_col_reserved_h,
    }
}

#[allow(clippy::too_many_arguments)]
fn solve_best_grid<'a>(
    reviews: &'a [Review],
    area_width_pt: f32,
    avail_height_pt: f32,
    is_landscape: bool,
    embed_store_card: Option<(&StoreProfile, Platform, f32, bool, bool)>,
    spotlight_first: bool,
    layout: &SelectionLayout,
    locale: &str,
) -> GridAttempt<'a> {
    let n = reviews.len();
    let has_embedded = embed_store_card.is_some();
    let max_cols = if n == 0 {
        1
    } else if has_embedded {
        if is_landscape {
            if n >= 7 { 4 } else if n >= 4 { 3 } else { 2 }
        } else if n >= 5 {
            3
        } else {
            2
        }
    } else if n <= 1 {
        1
    } else if is_landscape {
        if n >= 8 { 4 } else if n >= 5 { 3 } else { 2 }
    } else if n >= 6 {
        3
    } else {
        2
    };

    let min_cols = if has_embedded && n >= 1 && area_width_pt >= 310.0 {
        2
    } else {
        1
    };
    let candidate_cols: Vec<usize> = (min_cols..=max_cols.max(min_cols)).collect();

    let embedded_h_for = |cols: usize, gap: f32| -> f32 {
        if let Some((profile, platform, h_scale, show_leave_qr, show_read_qr)) = embed_store_card {
            let eff_cols = cols.min(n + 1).max(1);
            let col_w = (area_width_pt - ((eff_cols - 1) as f32) * gap) / (eff_cols as f32);
            measure_compact_sidebar_card(
                profile,
                platform,
                locale,
                col_w,
                h_scale,
                show_leave_qr,
                show_read_qr,
            )
            .total_h
        } else {
            0.0
        }
    };

    if layout.font_mode == "manual" {
        let pt = layout.manual_font_pt.clamp(7.5, 24.0);
        let gap = (pt * 0.95).clamp(8.0, 16.0);
        // Pick the column count that fits (preferring fewer wider columns when comfortable, or shortest height on overflow)
        let mut best: Option<GridAttempt<'a>> = None;
        for &c in &candidate_cols {
            let col_w = (area_width_pt - ((c - 1) as f32) * gap) / (c as f32);
            if c > min_cols && col_w < 140.0 {
                continue;
            }
            let emb_h = embedded_h_for(c, gap);
            let att = simulate_cards_placement(
                reviews,
                area_width_pt,
                c,
                pt,
                gap,
                spotlight_first,
                emb_h,
                layout,
                locale,
            );
            best = match best {
                None => Some(att),
                Some(prev) => {
                    let prev_fits = prev.used_height_pt <= avail_height_pt;
                    let att_fits = att.used_height_pt <= avail_height_pt;
                    if att_fits && !prev_fits {
                        Some(att)
                    } else if !att_fits && !prev_fits && att.used_height_pt < prev.used_height_pt {
                        Some(att)
                    } else {
                        Some(prev)
                    }
                }
            };
        }
        return best.unwrap_or_else(|| {
            let emb_h = embedded_h_for(min_cols, gap);
            simulate_cards_placement(
                reviews,
                area_width_pt,
                min_cols,
                pt,
                gap,
                spotlight_first,
                emb_h,
                layout,
                locale,
            )
        });
    }

    // Auto-Fit Mode: find the largest font size across candidate column counts that fits <= avail_height_pt!
    let max_font = if n <= 2 {
        16.5f32
    } else if n <= 4 {
        14.5f32
    } else {
        13.0f32
    };
    let min_font = if n >= 8 { 7.5f32 } else { 8.0f32 };

    let mut best_fitting: Option<GridAttempt<'a>> = None;
    let mut least_overflow: Option<GridAttempt<'a>> = None;

    for &c in &candidate_cols {
        // Binary search 14 steps (~0.001pt precision)
        let mut lo = min_font;
        let mut hi = max_font;
        let mut col_best_fit: Option<GridAttempt<'a>> = None;

        // First check if min_font even fits at column count `c`
        let min_gap = (min_font * 0.92).clamp(7.5, 14.0);
        let col_w = (area_width_pt - ((c - 1) as f32) * min_gap) / (c as f32);
        if c > min_cols && col_w < 135.0 {
            continue;
        }
        let min_emb_h = embedded_h_for(c, min_gap);
        let min_att = simulate_cards_placement(
            reviews,
            area_width_pt,
            c,
            min_font,
            min_gap,
            spotlight_first,
            min_emb_h,
            layout,
            locale,
        );

        if min_att.used_height_pt > avail_height_pt {
            least_overflow = match least_overflow {
                None => Some(min_att),
                Some(prev) => {
                    if min_att.used_height_pt < prev.used_height_pt {
                        Some(min_att)
                    } else {
                        Some(prev)
                    }
                }
            };
            continue;
        }

        for _ in 0..14 {
            let mid = 0.5 * (lo + hi);
            let gap = (mid * 0.92).clamp(7.5, 15.0);
            let emb_h = embedded_h_for(c, gap);
            let att = simulate_cards_placement(
                reviews,
                area_width_pt,
                c,
                mid,
                gap,
                spotlight_first,
                emb_h,
                layout,
                locale,
            );
            if att.used_height_pt <= avail_height_pt {
                lo = mid;
                col_best_fit = Some(att);
            } else {
                hi = mid;
            }
        }

        let winner = col_best_fit.unwrap_or(min_att);
        best_fitting = match best_fitting {
            None => Some(winner),
            Some(prev) => {
                // Prefer noticeably larger readable font size (> 0.35pt gain)
                if winner.font_pt > prev.font_pt + 0.35 {
                    Some(winner)
                } else {
                    Some(prev)
                }
            }
        };
    }

    if let Some(mut fit) = best_fitting {
        // Round to clean 0.1pt
        fit.font_pt = (fit.font_pt * 10.0).round() / 10.0;
        fit
    } else {
        least_overflow.unwrap_or_else(|| {
            let emb_h = embedded_h_for(min_cols, 8.0);
            simulate_cards_placement(
                reviews,
                area_width_pt,
                min_cols,
                min_font,
                8.0,
                spotlight_first,
                emb_h,
                layout,
                locale,
            )
        })
    }
}

fn render_demo_watermark_overlay(svg: &mut String, page_w: f32, page_h: f32) {
    // Top ribbon + diagonal repeating watermark text so Demo Mode posters are unmistakably labeled
    let _ = write!(
        svg,
        r##"<g opacity="0.22" pointer-events="none">"##
    );
    let step_y = 145.0f32;
    let step_x = 290.0f32;
    let mut row = -1i32;
    while (row as f32) * step_y < page_h + 180.0 {
        let mut col = -1i32;
        while (col as f32) * step_x < page_w + 260.0 {
            let cx = (col as f32) * step_x + ((row.rem_euclid(2)) as f32) * 110.0;
            let cy = (row as f32) * step_y;
            let _ = write!(
                svg,
                r##"<text x="{:.1}" y="{:.1}" transform="rotate(-24 {:.1} {:.1})" font-family="Inter, 'Noto Sans CJK TC', 'Noto Sans CJK SC', 'Noto Sans CJK JP', 'Noto Sans CJK KR', 'PingFang TC', 'PingFang SC', 'Hiragino Sans', 'Microsoft JhengHei', 'Microsoft YaHei', 'Malgun Gothic', 'Droid Sans Fallback', sans-serif" font-weight="700" font-size="22" fill="#B91C1C" letter-spacing="2">DEMO MODE · SAMPLE REVIEWS</text>"##,
                cx, cy, cx, cy
            );
            col += 1;
        }
        row += 1;
    }
    svg.push_str("</g>");

    // Crisp centered top-margin warning badge (sits cleanly inside top margin above header border)
    let badge_w = 196.0f32;
    let badge_h = 17.0f32;
    let bx = (page_w - badge_w) * 0.5;
    let by = 4.5f32;
    let _ = write!(
        svg,
        r##"<g pointer-events="none"><rect x="{:.1}" y="{:.1}" width="{:.1}" height="{:.1}" rx="8.5" fill="#FEF2F2" stroke="#DC2626" stroke-width="1.1"/><text x="{:.1}" y="{:.1}" text-anchor="middle" font-family="Inter, 'Noto Sans CJK TC', 'Noto Sans CJK SC', 'Noto Sans CJK JP', 'Noto Sans CJK KR', 'PingFang TC', 'PingFang SC', 'Hiragino Sans', 'Microsoft JhengHei', 'Microsoft YaHei', 'Malgun Gothic', 'Droid Sans Fallback', sans-serif" font-weight="700" font-size="8.6" fill="#B91C1C">DEMO MODE — FAKE SAMPLE DATA</text></g>"##,
        bx,
        by,
        badge_w,
        badge_h,
        bx + badge_w * 0.5,
        by + 11.7
    );
}

fn header_scale_for(header_size: &str) -> f32 {
    match header_size.trim().to_lowercase().as_str() {
        "compact" => 0.80,
        "large" => 1.18,
        "hero" => 1.36,
        _ => 1.00, // "standard"
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_header_qr_cluster_svg(
    svg: &mut String,
    theme: &BrandTheme,
    slots: &[QrSlotSpec<'_>],
    hx: f32,
    hy: f32,
    hdr_w: f32,
    hdr_h: f32,
    h_scale: f32,
    is_landscape: bool,
) -> (f32, Vec<PosterEditHotspot>) {
    let mut hotspots = Vec::new();
    if slots.is_empty() {
        return (0.0, hotspots);
    }

    let qr_ref_h = hdr_h.min((if is_landscape { 112.0 } else { 130.0 }) * h_scale);
    if slots.len() == 1 {
        let slot = &slots[0];
        if !is_landscape {
            let scan_pt = 8.4f32;
            let scan_w = measure_text_width_pt(slot.label, FontWeight::Bold, scan_pt);
            let qr_sz = (qr_ref_h - 32.0).clamp(52.0, 96.0);
            let col_w = qr_sz.max(scan_w).max(88.0) + 16.0;
            let col_cx = hx + hdr_w - 10.0 - col_w * 0.5;
            let label_qr_gap = 4.5f32;
            let stack_h = scan_pt + label_qr_gap + qr_sz;
            let stack_top = hy + (hdr_h - stack_h) * 0.5;
            let _ = write!(
                svg,
                r#"<text x="{:.2}" y="{:.2}" text-anchor="middle" font-family="Inter, 'Noto Sans CJK TC', 'Noto Sans CJK SC', 'Noto Sans CJK JP', 'Noto Sans CJK KR', 'PingFang TC', 'PingFang SC', 'Hiragino Sans', 'Microsoft JhengHei', 'Microsoft YaHei', 'Malgun Gothic', 'Droid Sans Fallback', sans-serif" font-weight="700" font-size="{:.2}" fill="{}">{}</text>"#,
                col_cx,
                stack_top + scan_pt * 0.85,
                scan_pt,
                theme.ink,
                xml_escape(slot.label)
            );
            let qx = col_cx - qr_sz * 0.5;
            let qy = stack_top + scan_pt + label_qr_gap;
            render_qr_slot_svg(svg, slot, qx, qy, qr_sz, theme.ink);
            hotspots.push(PosterEditHotspot {
                kind: slot.kind.to_string(),
                x_pt: col_cx - col_w * 0.5,
                y_pt: stack_top - 3.0,
                width_pt: col_w,
                height_pt: stack_h + 6.0,
            });
            return (col_w + 14.0, hotspots);
        } else {
            let scan_pt = (8.4 * h_scale).clamp(7.6, 10.5);
            let scan_w = measure_text_width_pt(slot.label, FontWeight::Bold, scan_pt);
            let label_qr_gap = 4.5f32;
            let qr_sz = (qr_ref_h - scan_pt - label_qr_gap - 16.0).clamp(50.0, 106.0);
            let qr_col_w = qr_sz.max(scan_w) + 12.0;
            let qr_col_cx = hx + hdr_w - 12.0 - qr_col_w * 0.5;
            let stack_h = scan_pt + label_qr_gap + qr_sz;
            let stack_top = hy + (hdr_h - stack_h) * 0.5;

            let _ = write!(
                svg,
                r#"<text x="{:.2}" y="{:.2}" text-anchor="middle" font-family="Inter, 'Noto Sans CJK TC', 'Noto Sans CJK SC', 'Noto Sans CJK JP', 'Noto Sans CJK KR', 'PingFang TC', 'PingFang SC', 'Hiragino Sans', 'Microsoft JhengHei', 'Microsoft YaHei', 'Malgun Gothic', 'Droid Sans Fallback', sans-serif" font-weight="700" font-size="{:.2}" fill="{}">{}</text>"#,
                qr_col_cx,
                stack_top + scan_pt * 0.85,
                scan_pt,
                theme.ink,
                xml_escape(slot.label)
            );
            let qx = qr_col_cx - qr_sz * 0.5;
            let qy = stack_top + scan_pt + label_qr_gap;
            render_qr_slot_svg(svg, slot, qx, qy, qr_sz, theme.ink);
            hotspots.push(PosterEditHotspot {
                kind: slot.kind.to_string(),
                x_pt: qr_col_cx - qr_col_w * 0.5,
                y_pt: stack_top - 3.0,
                width_pt: qr_col_w,
                height_pt: stack_h + 6.0,
            });
            return (12.0 + qr_col_w + 16.0, hotspots);
        }
    }

    // Two QR codes side-by-side: dynamically sized to fit cleanly without crowding title or score
    let pair_gap = if is_landscape { 10.0f32 } else { 8.0f32 };
    let right_pad = if is_landscape { 12.0f32 } else { 10.0f32 };
    let max_cluster_w = if is_landscape {
        (hdr_w * 0.30).clamp(150.0, 232.0)
    } else {
        ((hdr_w - 36.0) * 0.42).clamp(144.0, 212.0)
    };
    let max_unit_w = ((max_cluster_w - pair_gap) * 0.5).max(62.0);
    let base_pt = if is_landscape {
        (8.0 * h_scale).clamp(7.2, 9.8)
    } else {
        (7.8 * h_scale).clamp(7.0, 9.2)
    };

    let (pt0, lines0) = fit_qr_label_lines(slots[0].label, max_unit_w - 4.0, base_pt, 6.5);
    let (pt1, lines1) = fit_qr_label_lines(slots[1].label, max_unit_w - 4.0, base_pt, 6.5);
    let used_pt = pt0.min(pt1);
    let line_h = used_pt * 1.15;
    let max_lines = lines0.len().max(lines1.len());
    let label_h = (max_lines as f32) * line_h;
    let label_qr_gap = 4.0f32;

    let qr_sz = (qr_ref_h - label_h - label_qr_gap - 18.0)
        .min(max_unit_w - 6.0)
        .clamp(46.0, if is_landscape { 92.0 } else { 78.0 });

    let mut max_line_w = 0.0f32;
    for line in lines0.iter().chain(lines1.iter()) {
        max_line_w = max_line_w.max(measure_text_width_pt(line, FontWeight::Bold, used_pt));
    }
    let unit_w = qr_sz.max(max_line_w).min(max_unit_w - 4.0) + 6.0;
    let cluster_w = 2.0 * unit_w + pair_gap;
    let cluster_left = hx + hdr_w - right_pad - cluster_w;

    let stack_h = label_h + label_qr_gap + qr_sz;
    let stack_top = hy + (hdr_h - stack_h) * 0.5;
    let qr_y = stack_top + label_h + label_qr_gap;

    // Subtle vertical divider between the two QR units
    let div_x = cluster_left + unit_w + pair_gap * 0.5;
    let _ = write!(
        svg,
        r#"<line x1="{:.2}" y1="{:.2}" x2="{:.2}" y2="{:.2}" stroke="{}" stroke-width="0.8"/>"#,
        div_x,
        stack_top + 2.0,
        div_x,
        qr_y + qr_sz - 2.0,
        theme.header_border
    );

    let all_lines = [&lines0, &lines1];
    for (idx, slot) in slots.iter().take(2).enumerate() {
        let unit_left = cluster_left + (idx as f32) * (unit_w + pair_gap);
        let unit_cx = unit_left + unit_w * 0.5;
        let lines = all_lines[idx];
        let this_h = (lines.len() as f32) * line_h;
        let mut ly = stack_top + (label_h - this_h);
        for line in lines {
            let _ = write!(
                svg,
                r#"<text x="{:.2}" y="{:.2}" text-anchor="middle" font-family="Inter, 'Noto Sans CJK TC', 'Noto Sans CJK SC', 'Noto Sans CJK JP', 'Noto Sans CJK KR', 'PingFang TC', 'PingFang SC', 'Hiragino Sans', 'Microsoft JhengHei', 'Microsoft YaHei', 'Malgun Gothic', 'Droid Sans Fallback', sans-serif" font-weight="700" font-size="{:.2}" fill="{}">{}</text>"#,
                unit_cx,
                ly + used_pt * 0.85,
                used_pt,
                theme.ink,
                xml_escape(line)
            );
            ly += line_h;
        }
        let qx = unit_cx - qr_sz * 0.5;
        render_qr_slot_svg(svg, slot, qx, qr_y, qr_sz, theme.ink);
        hotspots.push(PosterEditHotspot {
            kind: slot.kind.to_string(),
            x_pt: unit_left - 1.5,
            y_pt: stack_top - 3.0,
            width_pt: unit_w + 3.0,
            height_pt: stack_h + 6.0,
        });
    }

    let reserved = right_pad + cluster_w + if is_landscape { 14.0 } else { 10.0 };
    (reserved, hotspots)
}

/// Renders both the Main Single-Page Review Poster SVG and the Standalone Counter QR Card SVG,
/// along with the exact `LayoutFitReport`.
pub fn render_poster_and_qr_svgs(
    profile: &StoreProfile,
    selected_reviews: &[Review],
    layout: &SelectionLayout,
) -> Result<PosterRenderResult, String> {
    let platform = Platform::from_str_lossy(&profile.platform)?;
    let theme = theme_for(platform);
    let locale = profile.poster_locale.as_str();
    let main_qr_slots = active_qr_slots(
        profile,
        locale,
        layout.show_qr_on_main,
        layout.show_read_qr_on_main,
    );
    let has_any_main_qr = !main_qr_slots.is_empty();

    let (page_w, page_h) = page_dimensions_pt(&layout.page_format, &layout.orientation);
    let is_landscape = page_w > page_h;
    let is_demo = profile.mode != "live" || selected_reviews.iter().any(|r| r.is_demo);

    let margin = (page_w.min(page_h) * 0.046).clamp(22.0, 34.0);
    let footer_h = 22.0f32;
    let h_scale = header_scale_for(&layout.header_size);

    let mut svg = String::with_capacity(32_768);
    let _ = write!(
        svg,
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {:.2} {:.2}" width="{:.2}pt" height="{:.2}pt">"#,
        page_w, page_h, page_w, page_h
    );
    // Solid light-mode page surface
    let _ = write!(
        svg,
        r#"<rect x="0" y="0" width="{:.2}" height="{:.2}" fill="{}"/>"#,
        page_w, page_h, theme.page_bg
    );

    let template = layout.template.trim().to_lowercase();
    let is_sidebar = template == "split_sidebar";
    let is_spotlight = template == "spotlight_hero";
    let embed_sidebar_card = is_sidebar;
    let mut main_edit_hotspots: Vec<PosterEditHotspot> = Vec::new();

    let (cards_x, cards_y, cards_w, cards_avail_h) = if embed_sidebar_card {
        // Split Sidebar: Store Info (+ optional QR) is an adaptive card embedded at top-left of the
        // full-width review grid so it takes only the space it needs and reviews flow beside & underneath!
        let content_h = page_h - 2.0 * margin - footer_h;
        (margin, margin, page_w - 2.0 * margin, content_h)
    } else if !has_any_main_qr {
        // Compact Top Header Banner (no QR): slimmer horizontal 2-column bar so the reclaimed vertical
        // height goes directly to fitting more reviews at larger font sizes!
        let hdr_w = page_w - 2.0 * margin;
        let hx = margin;
        let hy = margin;
        let based_str = format_based_on_reviews(profile.total_review_count, platform, locale);

        let score_num_pt = if is_landscape {
            (20.5 * h_scale).clamp(16.0, 26.0)
        } else {
            (19.0 * h_scale).clamp(15.0, 24.0)
        };
        let icon_sz = (11.0 * h_scale).clamp(9.0, 14.0);
        let stars_w = 5.0 * icon_sz + 4.0 * (icon_sz * 0.22);
        let based_pt = (7.7 * h_scale).clamp(7.0, 9.2);
        let based_w = measure_text_width_pt(&based_str, FontWeight::SemiBold, based_pt);
        let num_w = measure_text_width_pt(
            &format!("{:.1}", profile.overall_rating),
            FontWeight::Bold,
            score_num_pt,
        );
        let score_block_w = num_w + 10.0 + stars_w.max(based_w) + 22.0;
        let score_box_h = (icon_sz + based_pt + 16.0).max(score_num_pt + 16.0);

        let lx = hx + 24.0;
        let left_text_max_w = (hdr_w - 24.0 - score_block_w - 26.0).max(160.0);

        let pill_pt = (7.8 * h_scale).clamp(7.0, 9.4);
        let sup_pt = (8.4 * h_scale).clamp(7.5, 10.2);
        let title_pt = if is_landscape {
            (15.8 * h_scale).clamp(13.0, 21.5)
        } else {
            (15.0 * h_scale).clamp(12.5, 20.5)
        };
        let sub_pt = (8.4 * h_scale).clamp(7.5, 10.2);

        let info_m = measure_store_info_block(
            profile,
            platform,
            left_text_max_w,
            pill_pt,
            sup_pt,
            title_pt,
            sub_pt,
            3,
        );

        let pad_y = (8.0 * h_scale).clamp(6.5, 11.5);
        let hdr_h = (info_m.total_h + 2.0 * pad_y)
            .max(score_box_h + 14.0)
            .clamp(50.0, 185.0);

        let _ = write!(
            svg,
            r#"<rect x="{:.2}" y="{:.2}" width="{:.2}" height="{:.2}" rx="12" fill="{}" stroke="{}" stroke-width="1.3"/>"#,
            hx, hy, hdr_w, hdr_h, theme.header_bg, theme.header_border
        );
        let _ = write!(
            svg,
            r#"<rect x="{:.2}" y="{:.2}" width="5" height="{:.2}" rx="2.5" fill="{}"/>"#,
            hx + 11.0,
            hy + 10.0,
            (hdr_h - 20.0).max(20.0),
            theme.accent
        );

        let left_stack_top = hy + (hdr_h - info_m.total_h) * 0.5;
        main_edit_hotspots.push(draw_store_info_block_svg(
            &mut svg,
            &theme,
            &info_m,
            lx,
            left_stack_top,
        ));

        // Vertically centered compact Score Pill on the right
        let score_x = hx + hdr_w - 12.0 - score_block_w;
        let score_y = hy + (hdr_h - score_box_h) * 0.5;
        let _ = write!(
            svg,
            r#"<rect x="{:.2}" y="{:.2}" width="{:.2}" height="{:.2}" rx="9" fill="{}"/>"#,
            score_x, score_y, score_block_w, score_box_h, theme.accent_soft
        );
        let _ = write!(
            svg,
            r#"<text x="{:.2}" y="{:.2}" font-family="Inter, 'Noto Sans CJK TC', 'Noto Sans CJK SC', 'Noto Sans CJK JP', 'Noto Sans CJK KR', 'PingFang TC', 'PingFang SC', 'Hiragino Sans', 'Microsoft JhengHei', 'Microsoft YaHei', 'Malgun Gothic', 'Droid Sans Fallback', sans-serif" font-weight="700" font-size="{:.2}" fill="{}">{:.1}</text>"#,
            score_x + 10.0,
            score_y + score_box_h * 0.5 + score_num_pt * 0.32,
            score_num_pt,
            theme.ink,
            profile.overall_rating
        );
        let stars_x = score_x + 10.0 + num_w + 8.0;
        let right_stack_h = icon_sz + 4.0 + based_pt;
        let stars_y = score_y + (score_box_h - right_stack_h) * 0.5;
        render_rating_icons_svg(
            &mut svg,
            &theme,
            stars_x,
            stars_y,
            icon_sz,
            profile.overall_rating,
            "hdr_cmp",
        );
        let _ = write!(
            svg,
            r#"<text x="{:.2}" y="{:.2}" font-family="Inter, 'Noto Sans CJK TC', 'Noto Sans CJK SC', 'Noto Sans CJK JP', 'Noto Sans CJK KR', 'PingFang TC', 'PingFang SC', 'Hiragino Sans', 'Microsoft JhengHei', 'Microsoft YaHei', 'Malgun Gothic', 'Droid Sans Fallback', sans-serif" font-weight="600" font-size="{:.2}" fill="{}">{}</text>"#,
            stars_x,
            stars_y + icon_sz + 4.0 + based_pt * 0.82,
            based_pt,
            theme.ink_muted,
            xml_escape(&based_str)
        );

        let body_gap = 10.0f32;
        (
            margin,
            hy + hdr_h + body_gap,
            hdr_w,
            page_h - (hy + hdr_h + body_gap) - margin - footer_h,
        )
    } else {
        // Top Header Banner WITH QR (used by both `classic_grid` and `spotlight_hero`)
        // Adaptive height: compact when superscript/subscript are short or empty (reclaiming vertical space
        // for reviews and removing dead white space), and smoothly taller when multi-line!
        let hdr_w = page_w - 2.0 * margin;
        let hx = margin;
        let hy = margin;
        let based_str = format_based_on_reviews(profile.total_review_count, platform, locale);

        let base_qr_hdr_h = (if is_landscape { 88.0 } else { 98.0 } * h_scale).clamp(80.0, 164.0);
        // Probe QR cluster width once at base_qr_hdr_h (deterministic width due to qr_ref_h cap)
        let mut probe_svg = String::new();
        let (qr_reserved_w, _) = draw_header_qr_cluster_svg(
            &mut probe_svg,
            &theme,
            &main_qr_slots,
            hx,
            hy,
            hdr_w,
            base_qr_hdr_h,
            h_scale,
            is_landscape,
        );

        let hdr_h = if !is_landscape {
            let left_col_w = (hdr_w - 26.0 - qr_reserved_w - 8.0).max(180.0);
            let pill_pt = (8.3 * h_scale).clamp(7.6, 10.0);
            let sup_pt = (8.8 * h_scale).clamp(8.0, 10.6);
            let title_pt = (17.2 * h_scale).clamp(13.8, 23.5);
            let sub_pt = (8.8 * h_scale).clamp(7.8, 10.6);
            let info_m = measure_store_info_block(
                profile, platform, left_col_w, pill_pt, sup_pt, title_pt, sub_pt, 3,
            );
            let strip_h = (32.0 * h_scale).clamp(26.0, 42.0);
            let pad_y = (9.5 * h_scale).clamp(7.5, 13.0);
            let strip_gap = (7.0 * h_scale).clamp(5.5, 10.0);
            let left_needed_h = pad_y * 2.0 + info_m.total_h + strip_gap + strip_h;
            left_needed_h.max(base_qr_hdr_h).clamp(86.0, 235.0)
        } else {
            let score_num_pt = (26.0 * h_scale).clamp(20.0, 36.0);
            let icon_sz = (13.8 * h_scale).clamp(11.0, 18.0);
            let stars_w = 5.0 * icon_sz + 4.0 * (icon_sz * 0.22);
            let based_pt = (8.3 * h_scale).clamp(7.5, 10.0);
            let based_w = measure_text_width_pt(&based_str, FontWeight::SemiBold, based_pt);
            let score_block_w = score_num_pt * 1.65 + stars_w.max(based_w) + 28.0;
            let left_text_max_w = (hdr_w - 34.0 - qr_reserved_w - score_block_w - 16.0).max(160.0);

            let pill_pt = (8.5 * h_scale).clamp(7.8, 10.4);
            let sup_pt = (9.1 * h_scale).clamp(8.0, 11.0);
            let title_pt = (18.0 * h_scale).clamp(14.0, 24.5);
            let sub_pt = (9.2 * h_scale).clamp(8.0, 11.2);
            let info_m = measure_store_info_block(
                profile,
                platform,
                left_text_max_w,
                pill_pt,
                sup_pt,
                title_pt,
                sub_pt,
                3,
            );
            let pad_y = (10.5 * h_scale).clamp(8.0, 14.0);
            (info_m.total_h + 2.0 * pad_y)
                .max(base_qr_hdr_h)
                .clamp(84.0, 220.0)
        };

        let _ = write!(
            svg,
            r#"<rect x="{:.2}" y="{:.2}" width="{:.2}" height="{:.2}" rx="14" fill="{}" stroke="{}" stroke-width="1.3"/>"#,
            hx, hy, hdr_w, hdr_h, theme.header_bg, theme.header_border
        );
        // Left vertical brand accent bar
        let _ = write!(
            svg,
            r#"<rect x="{:.2}" y="{:.2}" width="6" height="{:.2}" rx="3" fill="{}"/>"#,
            hx + 12.0,
            hy + 14.0,
            (hdr_h - 28.0).max(24.0),
            theme.accent
        );

        let (qr_reserved_w, qr_hotspots) = draw_header_qr_cluster_svg(
            &mut svg,
            &theme,
            &main_qr_slots,
            hx,
            hy,
            hdr_w,
            hdr_h,
            h_scale,
            is_landscape,
        );
        main_edit_hotspots.extend(qr_hotspots);

        if !is_landscape {
            // Portrait Top Header: Vertically balanced Left Stack (Platform + Superscript -> Title -> Subscript -> Score Bar)
            let lx = hx + 26.0;
            let left_col_w = (hdr_w - 26.0 - qr_reserved_w - 8.0).max(180.0);
            let pill_pt = (8.3 * h_scale).clamp(7.6, 10.0);
            let sup_pt = (8.8 * h_scale).clamp(8.0, 10.6);
            let title_pt = (17.2 * h_scale).clamp(13.8, 23.5);
            let sub_pt = (8.8 * h_scale).clamp(7.8, 10.6);
            let info_m = measure_store_info_block(
                profile, platform, left_col_w, pill_pt, sup_pt, title_pt, sub_pt, 3,
            );

            let strip_h = (32.0 * h_scale).clamp(26.0, 42.0);
            let strip_gap = (7.5 * h_scale).clamp(5.5, 11.0);
            let combined_left_h = info_m.total_h + strip_gap + strip_h;
            let stack_top = hy + ((hdr_h - combined_left_h) * 0.5).max(7.5);

            main_edit_hotspots.push(draw_store_info_block_svg(
                &mut svg,
                &theme,
                &info_m,
                lx,
                stack_top,
            ));

            // Bottom Score Strip inside Portrait Header
            let strip_y = stack_top + info_m.total_h + strip_gap;
            let _ = write!(
                svg,
                r#"<rect x="{:.2}" y="{:.2}" width="{:.2}" height="{:.2}" rx="8" fill="{}"/>"#,
                lx, strip_y, left_col_w, strip_h, theme.accent_soft
            );
            let score_num_pt = (18.0 * h_scale).clamp(14.5, 23.5);
            let _ = write!(
                svg,
                r#"<text x="{:.2}" y="{:.2}" font-family="Inter, 'Noto Sans CJK TC', 'Noto Sans CJK SC', 'Noto Sans CJK JP', 'Noto Sans CJK KR', 'PingFang TC', 'PingFang SC', 'Hiragino Sans', 'Microsoft JhengHei', 'Microsoft YaHei', 'Malgun Gothic', 'Droid Sans Fallback', sans-serif" font-weight="700" font-size="{:.2}" fill="{}">{:.1}</text>"#,
                lx + 10.0,
                strip_y + strip_h * 0.5 + score_num_pt * 0.34,
                score_num_pt,
                theme.ink,
                profile.overall_rating
            );
            let icon_sz = (12.2 * h_scale).clamp(10.2, 15.8);
            let stars_x = lx + 14.0 + score_num_pt * 1.6;
            render_rating_icons_svg(
                &mut svg,
                &theme,
                stars_x,
                strip_y + (strip_h - icon_sz) * 0.5,
                icon_sz,
                profile.overall_rating,
                "hdr_pt",
            );
            let stars_w = 5.0 * icon_sz + 4.0 * (icon_sz * 0.22);
            let based_avail_w = (lx + left_col_w - (stars_x + stars_w + 18.0)).max(60.0);
            let mut based_pt = (8.3 * h_scale).clamp(7.5, 9.8);
            let measured_based_w = measure_text_width_pt(&based_str, FontWeight::SemiBold, based_pt);
            if measured_based_w > based_avail_w {
                based_pt = (based_pt * (based_avail_w / measured_based_w)).max(6.8);
            }
            let _ = write!(
                svg,
                r#"<text x="{:.2}" y="{:.2}" font-family="Inter, 'Noto Sans CJK TC', 'Noto Sans CJK SC', 'Noto Sans CJK JP', 'Noto Sans CJK KR', 'PingFang TC', 'PingFang SC', 'Hiragino Sans', 'Microsoft JhengHei', 'Microsoft YaHei', 'Malgun Gothic', 'Droid Sans Fallback', sans-serif" font-weight="600" font-size="{:.2}" fill="{}">{}</text>"#,
                stars_x + stars_w + 10.0,
                strip_y + strip_h * 0.5 + based_pt * 0.35,
                based_pt,
                theme.ink_muted,
                xml_escape(&based_str)
            );
        } else {
            // Landscape Top Header: Spacious 3-Column Single Row
            // (Platform + Superscript -> Store Title -> Optional Subscript | Score Pill | Stacked QR Unit(s))
            let score_num_pt = (26.0 * h_scale).clamp(20.0, 36.0);
            let icon_sz = (13.8 * h_scale).clamp(11.0, 18.0);
            let stars_w = 5.0 * icon_sz + 4.0 * (icon_sz * 0.22);
            let based_pt = (8.3 * h_scale).clamp(7.5, 10.0);
            let based_w = measure_text_width_pt(&based_str, FontWeight::SemiBold, based_pt);
            let score_block_w = score_num_pt * 1.65 + stars_w.max(based_w) + 28.0;

            let left_text_max_w = (hdr_w - 34.0 - qr_reserved_w - score_block_w - 16.0).max(160.0);
            let lx = hx + 28.0;

            let pill_pt = (8.5 * h_scale).clamp(7.8, 10.4);
            let sup_pt = (9.1 * h_scale).clamp(8.0, 11.0);
            let title_pt = (18.0 * h_scale).clamp(14.0, 24.5);
            let sub_pt = (9.2 * h_scale).clamp(8.0, 11.2);
            let info_m = measure_store_info_block(
                profile,
                platform,
                left_text_max_w,
                pill_pt,
                sup_pt,
                title_pt,
                sub_pt,
                3,
            );

            let info_top = hy + ((hdr_h - info_m.total_h) * 0.5).max(8.0);
            main_edit_hotspots.push(draw_store_info_block_svg(
                &mut svg,
                &theme,
                &info_m,
                lx,
                info_top,
            ));

            let score_x = hx + hdr_w - qr_reserved_w - score_block_w;
            let score_box_h = (hdr_h.min(130.0 * h_scale) - 22.0).clamp(54.0, 116.0);
            let score_y = hy + (hdr_h - score_box_h) * 0.5;
            let _ = write!(
                svg,
                r#"<rect x="{:.2}" y="{:.2}" width="{:.2}" height="{:.2}" rx="10" fill="{}"/>"#,
                score_x, score_y, score_block_w, score_box_h, theme.accent_soft
            );
            let num_y = score_y + score_box_h * 0.5 + score_num_pt * 0.28;
            let _ = write!(
                svg,
                r#"<text x="{:.2}" y="{:.2}" font-family="Inter, 'Noto Sans CJK TC', 'Noto Sans CJK SC', 'Noto Sans CJK JP', 'Noto Sans CJK KR', 'PingFang TC', 'PingFang SC', 'Hiragino Sans', 'Microsoft JhengHei', 'Microsoft YaHei', 'Malgun Gothic', 'Droid Sans Fallback', sans-serif" font-weight="700" font-size="{:.2}" fill="{}">{:.1}</text>"#,
                score_x + 12.0,
                num_y,
                score_num_pt,
                theme.ink,
                profile.overall_rating
            );
            let stars_x = score_x + 14.0 + score_num_pt * 1.55;
            let stars_y = score_y + score_box_h * 0.5 - icon_sz - 1.0;
            render_rating_icons_svg(
                &mut svg,
                &theme,
                stars_x,
                stars_y,
                icon_sz,
                profile.overall_rating,
                "hdr_top",
            );
            let _ = write!(
                svg,
                r#"<text x="{:.2}" y="{:.2}" font-family="Inter, 'Noto Sans CJK TC', 'Noto Sans CJK SC', 'Noto Sans CJK JP', 'Noto Sans CJK KR', 'PingFang TC', 'PingFang SC', 'Hiragino Sans', 'Microsoft JhengHei', 'Microsoft YaHei', 'Malgun Gothic', 'Droid Sans Fallback', sans-serif" font-weight="600" font-size="{:.2}" fill="{}">{}</text>"#,
                stars_x,
                stars_y + icon_sz + based_pt + 4.0,
                based_pt,
                theme.ink_muted,
                xml_escape(&based_str)
            );
        }

        let body_gap = 14.0f32;
        (
            margin,
            hy + hdr_h + body_gap,
            hdr_w,
            page_h - (hy + hdr_h + body_gap) - margin - footer_h,
        )
    };

    // Solve and draw selected reviews in full without ever truncating text
    let attempt = solve_best_grid(
        selected_reviews,
        cards_w,
        cards_avail_h,
        is_landscape,
        if embed_sidebar_card {
            Some((
                profile,
                platform,
                h_scale,
                layout.show_qr_on_main,
                layout.show_read_qr_on_main,
            ))
        } else {
            None
        },
        is_spotlight,
        layout,
        locale,
    );

    // Clip region ONLY on the page boundary so overflow doesn't corrupt footer in manual preview, while reporting overflow clearly
    let clip_h = (cards_avail_h + 4.0).max(20.0);
    let _ = write!(
        svg,
        r#"<clipPath id="cards_area_clip"><rect x="{:.2}" y="{:.2}" width="{:.2}" height="{:.2}"/></clipPath>"#,
        cards_x - 4.0,
        cards_y - 4.0,
        cards_w + 8.0,
        clip_h + 4.0
    );
    svg.push_str(r#"<g clip-path="url(#cards_area_clip)">"#);

    let mut card_slots: Vec<PosterCardSlot> = Vec::with_capacity(selected_reviews.len());
    let cards_region: PosterCardsRegion;

    if selected_reviews.is_empty() {
        let empty_gap = 12.0f32;
        let empty_cols = if embed_sidebar_card && cards_w >= 310.0 {
            2
        } else {
            1
        };
        let empty_col_w = if empty_cols == 2 {
            (cards_w - empty_gap) * 0.5
        } else {
            cards_w
        };
        let mut emb_h = 0.0f32;
        if embed_sidebar_card {
            let store_card_w = (cards_w * 0.36).clamp(160.0, 260.0);
            let (h, sbc_hotspots) = draw_compact_sidebar_card_svg(
                &mut svg,
                &theme,
                profile,
                platform,
                locale,
                cards_x,
                cards_y,
                store_card_w,
                h_scale,
                layout.show_qr_on_main,
                layout.show_read_qr_on_main,
            );
            emb_h = h;
            main_edit_hotspots.extend(sbc_hotspots);
            let empty_x = cards_x + store_card_w + 14.0;
            let empty_w = (cards_w - store_card_w - 14.0).max(120.0);
            let _ = write!(
                svg,
                r#"<rect x="{:.2}" y="{:.2}" width="{:.2}" height="{:.2}" rx="12" fill="{}" stroke="{}" stroke-dasharray="6 4"/><text x="{:.2}" y="{:.2}" text-anchor="middle" font-family="Inter, 'Noto Sans CJK TC', 'Noto Sans CJK SC', 'Noto Sans CJK JP', 'Noto Sans CJK KR', 'PingFang TC', 'PingFang SC', 'Hiragino Sans', 'Microsoft JhengHei', 'Microsoft YaHei', 'Malgun Gothic', 'Droid Sans Fallback', sans-serif" font-weight="600" font-size="12" fill="{}">Select or drag reviews on the left.</text>"#,
                empty_x,
                cards_y,
                empty_w,
                cards_avail_h.min(180.0),
                theme.card_bg,
                theme.card_border,
                empty_x + empty_w * 0.5,
                cards_y + 70.0,
                theme.ink_faint
            );
        } else {
            let _ = write!(
                svg,
                r#"<rect x="{:.2}" y="{:.2}" width="{:.2}" height="{:.2}" rx="12" fill="{}" stroke="{}" stroke-dasharray="6 4"/><text x="{:.2}" y="{:.2}" text-anchor="middle" font-family="Inter, 'Noto Sans CJK TC', 'Noto Sans CJK SC', 'Noto Sans CJK JP', 'Noto Sans CJK KR', 'PingFang TC', 'PingFang SC', 'Hiragino Sans', 'Microsoft JhengHei', 'Microsoft YaHei', 'Malgun Gothic', 'Droid Sans Fallback', sans-serif" font-weight="600" font-size="13" fill="{}">Select or drag reviews from the left to place them on this poster.</text>"#,
                cards_x,
                cards_y,
                cards_w,
                cards_avail_h.min(180.0),
                theme.card_bg,
                theme.card_border,
                cards_x + cards_w * 0.5,
                cards_y + 70.0,
                theme.ink_faint
            );
        }
        cards_region = PosterCardsRegion {
            x_pt: cards_x,
            y_pt: cards_y,
            width_pt: cards_w,
            avail_height_pt: cards_avail_h,
            gap_pt: empty_gap,
            column_width_pt: empty_col_w,
            columns: empty_cols,
            spotlight_first: is_spotlight,
            embedded_store_card_h_pt: emb_h,
        };
    } else {
        let gap = (attempt.font_pt * 0.92).clamp(7.5, 15.0);
        let col_w = if attempt.columns <= 1 {
            cards_w
        } else {
            (cards_w - ((attempt.columns - 1) as f32) * gap) / (attempt.columns as f32)
        };

        if embed_sidebar_card && attempt.embedded_store_card_h > 0.0 {
            let (_, sbc_hotspots) = draw_compact_sidebar_card_svg(
                &mut svg,
                &theme,
                profile,
                platform,
                locale,
                cards_x,
                cards_y,
                col_w,
                h_scale,
                layout.show_qr_on_main,
                layout.show_read_qr_on_main,
            );
            main_edit_hotspots.extend(sbc_hotspots);
        }

        for (idx, placed) in attempt.placements.iter().enumerate() {
            let cx = if placed.is_spotlight {
                cards_x
            } else {
                cards_x + (placed.col as f32) * (col_w + gap)
            };
            let cy = cards_y + placed.y_offset;
            let f_pt = if placed.is_spotlight {
                (attempt.font_pt * 1.14).min(21.0)
            } else {
                attempt.font_pt
            };
            card_slots.push(PosterCardSlot {
                review_id: placed.card.review.id,
                index: idx,
                col: placed.col,
                x_pt: cx,
                y_pt: cy,
                width_pt: placed.width,
                height_pt: placed.card.card_height_pt,
                is_spotlight: placed.is_spotlight,
            });
            draw_review_card_svg(
                &mut svg,
                &theme,
                &placed.card,
                cx,
                cy,
                placed.width,
                f_pt,
                locale,
                idx,
                placed.is_spotlight,
                layout.show_language_flags,
            );
        }

        cards_region = PosterCardsRegion {
            x_pt: cards_x,
            y_pt: cards_y,
            width_pt: cards_w,
            avail_height_pt: cards_avail_h,
            gap_pt: gap,
            column_width_pt: col_w,
            columns: attempt.columns,
            spotlight_first: is_spotlight,
            embedded_store_card_h_pt: attempt.embedded_store_card_h,
        };
    }
    svg.push_str("</g>");

    let overflow_pt = (attempt.used_height_pt - cards_avail_h).max(0.0);
    let fits_on_single_page = overflow_pt <= 0.5;

    // Visual red dashed overflow indicator at bottom of cards area when manual font size overflows
    if !fits_on_single_page {
        let wy = cards_y + cards_avail_h - 2.0;
        let _ = write!(
            svg,
            r##"<line x1="{:.2}" y1="{:.2}" x2="{:.2}" y2="{:.2}" stroke="#DC2626" stroke-width="2" stroke-dasharray="6 4"/>"##,
            cards_x,
            wy,
            cards_x + cards_w,
            wy
        );
    }

    // Bottom Capture Timestamp & Authenticity Footer
    let footer_text = format_captured_footer(&profile.captured_at, platform, locale);
    let fy = page_h - margin * 0.55;
    let _ = write!(
        svg,
        r#"<text x="{:.2}" y="{:.2}" text-anchor="middle" font-family="Inter, 'Noto Sans CJK TC', 'Noto Sans CJK SC', 'Noto Sans CJK JP', 'Noto Sans CJK KR', 'PingFang TC', 'PingFang SC', 'Hiragino Sans', 'Microsoft JhengHei', 'Microsoft YaHei', 'Malgun Gothic', 'Droid Sans Fallback', sans-serif" font-weight="400" font-size="8.5" fill="{}">{}</text>"#,
        page_w * 0.5,
        fy,
        theme.ink_faint,
        xml_escape(&footer_text)
    );

    if is_demo {
        render_demo_watermark_overlay(&mut svg, page_w, page_h);
    }

    svg.push_str("</svg>");

    let warning_message = if !fits_on_single_page {
        Some(format!(
            "Selected reviews exceed 1 page by {:.0} pt. Switch Font Size to Auto-Fit, lower font size, shrink the header, or uncheck 1 review so no text is clipped.",
            overflow_pt
        ))
    } else {
        None
    };

    let (card_leave_qr, card_read_qr) = if !layout.show_qr_on_main && !layout.show_read_qr_on_main {
        (true, false)
    } else {
        (layout.show_qr_on_main, layout.show_read_qr_on_main)
    };
    let (standalone_qr_svg, qr_card_edit_hotspots) =
        render_standalone_qr_card_with_hotspots(profile, card_leave_qr, card_read_qr)?;

    Ok(PosterRenderResult {
        main_poster_svg: svg,
        standalone_qr_svg,
        fit_report: LayoutFitReport {
            fits_on_single_page,
            effective_font_pt: attempt.font_pt,
            columns_used: attempt.columns,
            selected_count: selected_reviews.len(),
            used_height_pt: (attempt.used_height_pt * 10.0).round() / 10.0,
            available_height_pt: (cards_avail_h * 10.0).round() / 10.0,
            overflow_pt: (overflow_pt * 10.0).round() / 10.0,
            page_width_pt: page_w,
            page_height_pt: page_h,
            is_demo_watermarked: is_demo,
            warning_message,
        },
        cards_region,
        card_slots,
        main_edit_hotspots,
        qr_card_edit_hotspots,
    })
}

/// Always generates the standalone printable Counter / Table-Tent QR Card (`298 x 420 pt`, A6 portrait)
/// even when the user removes the QR code from the main review poster.
pub fn render_standalone_qr_card_svg(profile: &StoreProfile) -> Result<String, String> {
    Ok(render_standalone_qr_card_with_hotspots(profile, true, false)?.0)
}

/// Renders the standalone QR card for a chosen `qr_mode` (`"read"` | `"leave"` | `"both"`)
/// and `card_shape` (`"portrait"` | `"landscape"` | `"square"`).
pub fn render_standalone_qr_card_for_mode(
    profile: &StoreProfile,
    qr_mode: &str,
    card_shape: &str,
) -> Result<(String, Vec<PosterEditHotspot>), String> {
    let (show_leave, show_read) = match qr_mode.trim().to_lowercase().as_str() {
        "read" => (false, true),
        "both" => (true, true),
        _ => (true, false),
    };
    render_standalone_qr_card_with_options(profile, show_leave, show_read, card_shape)
}

fn render_standalone_qr_card_with_hotspots(
    profile: &StoreProfile,
    show_leave_qr: bool,
    show_read_qr: bool,
) -> Result<(String, Vec<PosterEditHotspot>), String> {
    render_standalone_qr_card_with_options(profile, show_leave_qr, show_read_qr, "portrait")
}

fn render_standalone_qr_card_with_options(
    profile: &StoreProfile,
    show_leave_qr: bool,
    show_read_qr: bool,
    card_shape: &str,
) -> Result<(String, Vec<PosterEditHotspot>), String> {
    let platform = Platform::from_str_lossy(&profile.platform)?;
    let theme = theme_for(platform);
    let locale = profile.poster_locale.as_str();
    let slots = active_qr_slots(profile, locale, show_leave_qr, show_read_qr);
    let shape = match card_shape.trim().to_lowercase().as_str() {
        "landscape" => "landscape",
        "square" => "square",
        _ => "portrait",
    };

    let (w, h) = match shape {
        "landscape" => (419.53f32, 297.64f32), // A6 landscape (148 x 105 mm)
        "square" => (340.16f32, 340.16f32),    // 120 x 120 mm square counter card
        _ => (297.64f32, 419.53f32),           // A6 portrait (105 x 148 mm)
    };
    let is_demo = profile.mode != "live";
    let mut hotspots = Vec::new();

    let mut svg = String::with_capacity(8192);
    let _ = write!(
        svg,
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {:.2} {:.2}" width="{:.2}pt" height="{:.2}pt">"#,
        w, h, w, h
    );
    let _ = write!(
        svg,
        r#"<rect x="0" y="0" width="{:.2}" height="{:.2}" fill="{}"/>"#,
        w, h, theme.page_bg
    );

    let pad_outer = if shape == "portrait" { 16.0f32 } else { 14.0f32 };
    let _ = write!(
        svg,
        r#"<rect x="{:.2}" y="{:.2}" width="{:.2}" height="{:.2}" rx="16" fill="{}" stroke="{}" stroke-width="1.5"/>"#,
        pad_outer,
        pad_outer,
        w - 2.0 * pad_outer,
        h - 2.0 * pad_outer,
        theme.card_bg,
        theme.header_border
    );

    if shape == "landscape" {
        if slots.len() <= 1 {
            // Landscape Single-QR Card: Left Store Info + Score | Right Large QR + CTA
            let slot = slots
                .first()
                .expect("standalone QR card always has at least 1 slot");
            let _ = write!(
                svg,
                r#"<rect x="24" y="28" width="5" height="{:.2}" rx="2.5" fill="{}"/>"#,
                h - 56.0,
                theme.accent
            );

            let left_x = 38.0f32;
            let left_w = 192.0f32;
            let info_m = measure_store_info_block(
                profile, platform, left_w, 8.6, 8.8, 16.0, 8.6, 3,
            );
            let based_str = format_based_on_reviews(profile.total_review_count, platform, locale);
            let score_num_pt = 19.0f32;
            let icon_sz = 11.2f32;
            let based_pt = 7.8f32;
            let num_w = measure_text_width_pt(
                &format!("{:.1}", profile.overall_rating),
                FontWeight::Bold,
                score_num_pt,
            );
            let stars_w = 5.0 * icon_sz + 4.0 * (icon_sz * 0.22);
            let box_inner_w = (left_w - 18.0).max(80.0);
            let inline_stars = num_w + 8.0 + stars_w <= box_inner_w;
            let based_lines: Vec<String> = wrap_text_lines(&based_str, box_inner_w, FontWeight::SemiBold, based_pt)
                .into_iter()
                .take(2)
                .collect();
            let top_row_h = if inline_stars {
                score_num_pt.max(icon_sz)
            } else {
                score_num_pt + 4.0 + icon_sz
            };
            let score_box_h = 8.0 + top_row_h + 5.0 + (based_lines.len() as f32) * (based_pt * 1.25) + 8.0;

            let left_gap = 12.0f32;
            let left_total_h = info_m.total_h + left_gap + score_box_h;
            let left_top = ((h - left_total_h) * 0.5).max(28.0);
            hotspots.push(draw_store_info_block_svg(&mut svg, &theme, &info_m, left_x, left_top));

            let score_y = left_top + info_m.total_h + left_gap;
            let _ = write!(
                svg,
                r#"<rect x="{:.2}" y="{:.2}" width="{:.2}" height="{:.2}" rx="8" fill="{}"/>"#,
                left_x, score_y, left_w, score_box_h, theme.accent_soft
            );
            let mut by = score_y + 8.0;
            let _ = write!(
                svg,
                r#"<text x="{:.2}" y="{:.2}" font-family="Inter, 'Noto Sans CJK TC', 'Noto Sans CJK SC', 'Noto Sans CJK JP', 'Noto Sans CJK KR', 'PingFang TC', 'PingFang SC', 'Hiragino Sans', 'Microsoft JhengHei', 'Microsoft YaHei', 'Malgun Gothic', 'Droid Sans Fallback', sans-serif" font-weight="700" font-size="{:.2}" fill="{}">{:.1}</text>"#,
                left_x + 9.0,
                by + score_num_pt * 0.82,
                score_num_pt,
                theme.ink,
                profile.overall_rating
            );
            if inline_stars {
                render_rating_icons_svg(
                    &mut svg,
                    &theme,
                    left_x + 9.0 + num_w + 7.0,
                    by + (score_num_pt - icon_sz) * 0.5,
                    icon_sz,
                    profile.overall_rating,
                    "qr_card_ls",
                );
                by += score_num_pt.max(icon_sz) + 5.0;
            } else {
                by += score_num_pt + 4.0;
                render_rating_icons_svg(
                    &mut svg,
                    &theme,
                    left_x + 9.0,
                    by,
                    icon_sz,
                    profile.overall_rating,
                    "qr_card_ls",
                );
                by += icon_sz + 5.0;
            }
            for bl in &based_lines {
                let _ = write!(
                    svg,
                    r#"<text x="{:.2}" y="{:.2}" font-family="Inter, 'Noto Sans CJK TC', 'Noto Sans CJK SC', 'Noto Sans CJK JP', 'Noto Sans CJK KR', 'PingFang TC', 'PingFang SC', 'Hiragino Sans', 'Microsoft JhengHei', 'Microsoft YaHei', 'Malgun Gothic', 'Droid Sans Fallback', sans-serif" font-weight="600" font-size="{:.2}" fill="{}">{}</text>"#,
                    left_x + 9.0,
                    by + based_pt * 0.85,
                    based_pt,
                    theme.ink_muted,
                    xml_escape(bl)
                );
                by += based_pt * 1.25;
            }

            // Vertical divider
            let div_x = 242.0f32;
            let _ = write!(
                svg,
                r#"<line x1="{:.2}" y1="32" x2="{:.2}" y2="{:.2}" stroke="{}" stroke-width="1.0"/>"#,
                div_x,
                div_x,
                h - 32.0,
                theme.header_border
            );

            // Right QR block
            let right_x = div_x + 12.0;
            let right_w = w - pad_outer - 12.0 - right_x;
            let right_cx = right_x + right_w * 0.5;
            let (cta_pt, cta_lines) = fit_qr_label_lines(slot.label, right_w, 13.0, 9.5);
            let cta_line_h = cta_pt * 1.22;
            let cta_h = (cta_lines.len() as f32) * cta_line_h;
            let qr_sz = right_w.min(134.0);
            let qr_cta_gap = 12.0f32;
            let stack_h = qr_sz + qr_cta_gap + cta_h;
            let qr_y = ((h - stack_h) * 0.5).max(28.0);
            let qx = right_cx - qr_sz * 0.5;

            render_qr_slot_svg(&mut svg, slot, qx, qr_y, qr_sz, theme.ink);
            let mut ly = qr_y + qr_sz + qr_cta_gap;
            for line in &cta_lines {
                let _ = write!(
                    svg,
                    r#"<text x="{:.2}" y="{:.2}" text-anchor="middle" font-family="Inter, 'Noto Sans CJK TC', 'Noto Sans CJK SC', 'Noto Sans CJK JP', 'Noto Sans CJK KR', 'PingFang TC', 'PingFang SC', 'Hiragino Sans', 'Microsoft JhengHei', 'Microsoft YaHei', 'Malgun Gothic', 'Droid Sans Fallback', sans-serif" font-weight="700" font-size="{:.2}" fill="{}">{}</text>"#,
                    right_cx,
                    ly + cta_pt * 0.85,
                    cta_pt,
                    theme.accent,
                    xml_escape(line)
                );
                ly += cta_line_h;
            }
            hotspots.push(PosterEditHotspot {
                kind: slot.kind.to_string(),
                x_pt: qx - 4.0,
                y_pt: qr_y - 4.0,
                width_pt: qr_sz + 8.0,
                height_pt: stack_h + 8.0,
            });
        } else {
            // Landscape Dual-QR Card: Compact Top Store Header + Two Generous Side-by-Side QRs
            let _ = write!(
                svg,
                r#"<rect x="28" y="24" width="{:.2}" height="5" rx="2.5" fill="{}"/>"#,
                w - 56.0,
                theme.accent
            );

            let hdr_x = 28.0f32;
            let hdr_y = 36.0f32;
            let hdr_w = w - 56.0;
            let score_pill_w = 114.0f32;
            let info_w = (hdr_w - score_pill_w - 12.0).max(160.0);
            let info_m = measure_store_info_block(
                profile, platform, info_w, 8.2, 8.4, 14.2, 8.0, 2,
            );
            hotspots.push(draw_store_info_block_svg(&mut svg, &theme, &info_m, hdr_x, hdr_y));

            let score_x = hdr_x + hdr_w - score_pill_w;
            let score_h = 44.0f32;
            let score_y = hdr_y + ((info_m.total_h - score_h) * 0.5).max(0.0);
            let _ = write!(
                svg,
                r#"<rect x="{:.2}" y="{:.2}" width="{:.2}" height="{:.2}" rx="8" fill="{}"/>"#,
                score_x, score_y, score_pill_w, score_h, theme.accent_soft
            );
            let icon_sz = 11.2f32;
            let icons_w = 5.0 * icon_sz + 4.0 * (icon_sz * 0.22);
            let rating_txt = format!("{:.1}", profile.overall_rating);
            let num_w = measure_text_width_pt(&rating_txt, FontWeight::Bold, 14.5);
            let row_w = num_w + 6.0 + icons_w;
            let rx_s = score_x + (score_pill_w - row_w) * 0.5;
            let _ = write!(
                svg,
                r#"<text x="{:.2}" y="{:.2}" font-family="Inter, 'Noto Sans CJK TC', 'Noto Sans CJK SC', 'Noto Sans CJK JP', 'Noto Sans CJK KR', 'PingFang TC', 'PingFang SC', 'Hiragino Sans', 'Microsoft JhengHei', 'Microsoft YaHei', 'Malgun Gothic', 'Droid Sans Fallback', sans-serif" font-weight="700" font-size="14.5" fill="{}">{}</text>"#,
                rx_s,
                score_y + 21.0,
                theme.ink,
                rating_txt
            );
            render_rating_icons_svg(
                &mut svg,
                &theme,
                rx_s + num_w + 6.0,
                score_y + 10.5,
                icon_sz,
                profile.overall_rating,
                "qr_card_ld",
            );
            let based_short = format_based_on_reviews(profile.total_review_count, platform, locale);
            let mut bp = 7.2f32;
            let bw = measure_text_width_pt(&based_short, FontWeight::SemiBold, bp);
            if bw > score_pill_w - 10.0 && bw > 0.0 {
                bp = (bp * ((score_pill_w - 10.0) / bw)).max(5.8);
            }
            let _ = write!(
                svg,
                r#"<text x="{:.2}" y="{:.2}" text-anchor="middle" font-family="Inter, 'Noto Sans CJK TC', 'Noto Sans CJK SC', 'Noto Sans CJK JP', 'Noto Sans CJK KR', 'PingFang TC', 'PingFang SC', 'Hiragino Sans', 'Microsoft JhengHei', 'Microsoft YaHei', 'Malgun Gothic', 'Droid Sans Fallback', sans-serif" font-weight="600" font-size="{:.2}" fill="{}">{}</text>"#,
                score_x + score_pill_w * 0.5,
                score_y + 35.5,
                bp,
                theme.ink_muted,
                xml_escape(&based_short)
            );

            let div_y = hdr_y + info_m.total_h.max(score_h) + 8.0;
            let _ = write!(
                svg,
                r#"<line x1="28" y1="{:.2}" x2="{:.2}" y2="{:.2}" stroke="{}" stroke-width="0.9"/>"#,
                div_y,
                w - 28.0,
                div_y,
                theme.header_border
            );

            let avail_bottom = h - pad_outer - 10.0;
            let qr_area_top = div_y + 8.0;
            let avail_h = (avail_bottom - qr_area_top).max(100.0);
            let pair_gap = 20.0f32;
            let slot_w = ((w - 56.0 - pair_gap) * 0.5).clamp(130.0, 172.0);
            let pair_w = 2.0 * slot_w + pair_gap;
            let pair_left = (w - pair_w) * 0.5;

            let (pt0, lines0) = fit_qr_label_lines(slots[0].label, slot_w, 11.8, 8.8);
            let (pt1, lines1) = fit_qr_label_lines(slots[1].label, slot_w, 11.8, 8.8);
            let used_pt = pt0.min(pt1);
            let line_h = used_pt * 1.20;
            let max_label_h = (lines0.len().max(lines1.len()) as f32) * line_h;
            let label_gap = 10.0f32;
            let qr_sz = (avail_h - label_gap - max_label_h).clamp(76.0, 124.0);
            let block_h = qr_sz + label_gap + max_label_h;
            let qr_y = qr_area_top + ((avail_h - block_h) * 0.5).max(0.0);

            let _ = write!(
                svg,
                r#"<line x1="{:.2}" y1="{:.2}" x2="{:.2}" y2="{:.2}" stroke="{}" stroke-width="1.0"/>"#,
                w * 0.5,
                qr_y + 4.0,
                w * 0.5,
                qr_y + block_h - 2.0,
                theme.header_border
            );

            let all_lines = [&lines0, &lines1];
            for (idx, slot) in slots.iter().take(2).enumerate() {
                let sx = pair_left + (idx as f32) * (slot_w + pair_gap);
                let scx = sx + slot_w * 0.5;
                let qx = scx - qr_sz * 0.5;
                render_qr_slot_svg(&mut svg, slot, qx, qr_y, qr_sz, theme.ink);

                let mut ly = qr_y + qr_sz + label_gap;
                for line in all_lines[idx] {
                    let _ = write!(
                        svg,
                        r#"<text x="{:.2}" y="{:.2}" text-anchor="middle" font-family="Inter, 'Noto Sans CJK TC', 'Noto Sans CJK SC', 'Noto Sans CJK JP', 'Noto Sans CJK KR', 'PingFang TC', 'PingFang SC', 'Hiragino Sans', 'Microsoft JhengHei', 'Microsoft YaHei', 'Malgun Gothic', 'Droid Sans Fallback', sans-serif" font-weight="700" font-size="{:.2}" fill="{}">{}</text>"#,
                        scx,
                        ly + used_pt * 0.85,
                        used_pt,
                        theme.accent,
                        xml_escape(line)
                    );
                    ly += line_h;
                }

                hotspots.push(PosterEditHotspot {
                    kind: slot.kind.to_string(),
                    x_pt: sx - 2.0,
                    y_pt: qr_y - 4.0,
                    width_pt: slot_w + 4.0,
                    height_pt: block_h + 8.0,
                });
            }
        }

        if is_demo {
            render_demo_watermark_overlay(&mut svg, w, h);
        }
        svg.push_str("</svg>");
        return Ok((svg, hotspots));
    }

    // Portrait & Square Cards: Top Centered Store Info + Score + Centered 1-QR or Dual-QR Row
    let is_square = shape == "square";
    let accent_inset = if is_square { 30.0f32 } else { 34.0f32 };
    let accent_y = if is_square { 24.0f32 } else { 28.0f32 };
    let _ = write!(
        svg,
        r#"<rect x="{:.2}" y="{:.2}" width="{:.2}" height="{:.2}" rx="3" fill="{}"/>"#,
        accent_inset,
        accent_y,
        w - 2.0 * accent_inset,
        if is_square { 5.0 } else { 6.0 },
        theme.accent
    );

    // Platform badge + optional Superscript (always right of the platform pill!)
    let card_content_w = w - 2.0 * (pad_outer + 16.0);
    let info_top_y = if is_square { 36.0f32 } else { 44.0f32 };
    let mut cy = info_top_y;
    let pill_pt = if is_square { 8.8f32 } else { 9.5f32 };
    let (pill_w, pill_h) = measure_platform_pill_dims(platform, pill_pt);
    let sup_trimmed = profile.store_subtitle.trim();
    if sup_trimmed.is_empty() {
        let _ = render_platform_pill_svg(&mut svg, &theme, (w - pill_w) * 0.5, cy, pill_pt);
        cy += pill_h + if is_square { 7.0 } else { 10.0 };
    } else {
        let sup_pt = if is_square { 8.4f32 } else { 9.0f32 };
        let sup_gap = 7.0f32;
        let sup_max_w = (card_content_w - pill_w - sup_gap).max(70.0);
        let sup_lines: Vec<String> = wrap_text_lines(sup_trimmed, sup_max_w, FontWeight::Regular, sup_pt)
            .into_iter()
            .take(2)
            .collect();
        let sup_line_h = sup_pt * 1.22;
        if sup_lines.len() == 1 {
            let line_w = measure_text_width_pt(&sup_lines[0], FontWeight::Regular, sup_pt).min(sup_max_w);
            let row_w = pill_w + sup_gap + line_w;
            let row_x = (w - row_w) * 0.5;
            let _ = render_platform_pill_svg(&mut svg, &theme, row_x, cy, pill_pt);
            let _ = write!(
                svg,
                r#"<text x="{:.2}" y="{:.2}" font-family="Inter, 'Noto Sans CJK TC', 'Noto Sans CJK SC', 'Noto Sans CJK JP', 'Noto Sans CJK KR', 'PingFang TC', 'PingFang SC', 'Hiragino Sans', 'Microsoft JhengHei', 'Microsoft YaHei', 'Malgun Gothic', 'Droid Sans Fallback', sans-serif" font-weight="500" font-size="{:.2}" fill="{}">{}</text>"#,
                row_x + pill_w + sup_gap,
                cy + pill_h * 0.5 + sup_pt * 0.34,
                sup_pt,
                theme.ink_muted,
                xml_escape(&sup_lines[0])
            );
            cy += pill_h + if is_square { 7.0 } else { 10.0 };
        } else {
            let row_x = pad_outer + 16.0;
            let _ = render_platform_pill_svg(&mut svg, &theme, row_x, cy, pill_pt);
            let mut sy = cy;
            for line in &sup_lines {
                let _ = write!(
                    svg,
                    r#"<text x="{:.2}" y="{:.2}" font-family="Inter, 'Noto Sans CJK TC', 'Noto Sans CJK SC', 'Noto Sans CJK JP', 'Noto Sans CJK KR', 'PingFang TC', 'PingFang SC', 'Hiragino Sans', 'Microsoft JhengHei', 'Microsoft YaHei', 'Malgun Gothic', 'Droid Sans Fallback', sans-serif" font-weight="500" font-size="{:.2}" fill="{}">{}</text>"#,
                    row_x + pill_w + sup_gap,
                    sy + sup_pt * 0.86,
                    sup_pt,
                    theme.ink_muted,
                    xml_escape(line)
                );
                sy += sup_line_h;
            }
            cy += pill_h.max((sup_lines.len() as f32) * sup_line_h) + if is_square { 6.0 } else { 8.0 };
        }
    }

    // Store Name
    let name_pt = if is_square { 15.0f32 } else { 16.0f32 };
    let name_lines: Vec<String> = wrap_text_lines(&profile.store_name, card_content_w, FontWeight::Bold, name_pt)
        .into_iter()
        .take(2)
        .collect();
    for nl in &name_lines {
        let _ = write!(
            svg,
            r#"<text x="{:.2}" y="{:.2}" text-anchor="middle" font-family="Inter, 'Noto Sans CJK TC', 'Noto Sans CJK SC', 'Noto Sans CJK JP', 'Noto Sans CJK KR', 'PingFang TC', 'PingFang SC', 'Hiragino Sans', 'Microsoft JhengHei', 'Microsoft YaHei', 'Malgun Gothic', 'Droid Sans Fallback', sans-serif" font-weight="700" font-size="{:.2}" fill="{}">{}</text>"#,
            w * 0.5,
            cy + name_pt * 0.84,
            name_pt,
            theme.ink,
            xml_escape(nl)
        );
        cy += name_pt * 1.18;
    }

    // Optional Subscript below Store Name
    let sub_trimmed = profile.store_subscript.trim();
    if !sub_trimmed.is_empty() {
        cy += 2.0;
        let sub_pt = if is_square { 8.4f32 } else { 9.0f32 };
        let sub_lines: Vec<String> = wrap_text_lines(sub_trimmed, card_content_w, FontWeight::Regular, sub_pt)
            .into_iter()
            .take(if is_square { 2 } else { 3 })
            .collect();
        for sl in &sub_lines {
            let _ = write!(
                svg,
                r#"<text x="{:.2}" y="{:.2}" text-anchor="middle" font-family="Inter, 'Noto Sans CJK TC', 'Noto Sans CJK SC', 'Noto Sans CJK JP', 'Noto Sans CJK KR', 'PingFang TC', 'PingFang SC', 'Hiragino Sans', 'Microsoft JhengHei', 'Microsoft YaHei', 'Malgun Gothic', 'Droid Sans Fallback', sans-serif" font-weight="400" font-size="{:.2}" fill="{}">{}</text>"#,
                w * 0.5,
                cy + sub_pt * 0.85,
                sub_pt,
                theme.ink_muted,
                xml_escape(sl)
            );
            cy += sub_pt * 1.24;
        }
    }

    hotspots.push(PosterEditHotspot {
        kind: "store_info".to_string(),
        x_pt: 28.0,
        y_pt: info_top_y - 4.0,
        width_pt: w - 56.0,
        height_pt: (cy - info_top_y).max(24.0) + 8.0,
    });

    // Current Overall Score badge
    cy += if is_square { 4.0 } else { 6.0 };
    let icon_sz = if is_square { 13.0f32 } else { 14.0f32 };
    let icons_total_w = 5.0 * icon_sz + 4.0 * (icon_sz * 0.22);
    let row_w = 34.0 + icons_total_w;
    let rx_start = (w - row_w) * 0.5;
    let _ = write!(
        svg,
        r#"<text x="{:.2}" y="{:.2}" font-family="Inter, 'Noto Sans CJK TC', 'Noto Sans CJK SC', 'Noto Sans CJK JP', 'Noto Sans CJK KR', 'PingFang TC', 'PingFang SC', 'Hiragino Sans', 'Microsoft JhengHei', 'Microsoft YaHei', 'Malgun Gothic', 'Droid Sans Fallback', sans-serif" font-weight="700" font-size="{:.2}" fill="{}">{:.1}</text>"#,
        rx_start,
        cy + 12.0,
        if is_square { 14.0 } else { 15.0 },
        theme.ink,
        profile.overall_rating
    );
    render_rating_icons_svg(
        &mut svg,
        &theme,
        rx_start + 30.0,
        cy,
        icon_sz,
        profile.overall_rating,
        "qr_card",
    );
    cy += if is_square { 19.0 } else { 22.0 };

    if slots.len() <= 1 {
        let slot = slots.first().expect("standalone QR card always has at least 1 slot");
        // Dynamically fit QR code into remaining height so multi-line superscript/subscript never clips
        let avail_for_qr_block = (h - pad_outer - 12.0 - cy).max(115.0);
        let qr_sz = (avail_for_qr_block - 30.0).clamp(
            if is_square { 92.0 } else { 112.0 },
            if is_square { 152.0 } else { 176.0 },
        );
        let block_h = qr_sz + 24.0;
        let qr_y = cy + ((avail_for_qr_block - block_h) * 0.38).max(2.0);
        let qx = (w - qr_sz) * 0.5;
        render_qr_slot_svg(&mut svg, slot, qx, qr_y, qr_sz, theme.ink);
        hotspots.push(PosterEditHotspot {
            kind: slot.kind.to_string(),
            x_pt: qx - 4.0,
            y_pt: qr_y - 4.0,
            width_pt: qr_sz + 8.0,
            height_pt: qr_sz + 8.0,
        });
        let cta_pt = if is_square { 13.0f32 } else { 14.0f32 };
        let cta_y = qr_y + qr_sz + if is_square { 20.0 } else { 22.0 };

        // Call to Action
        let _ = write!(
            svg,
            r#"<text x="{:.2}" y="{:.2}" text-anchor="middle" font-family="Inter, 'Noto Sans CJK TC', 'Noto Sans CJK SC', 'Noto Sans CJK JP', 'Noto Sans CJK KR', 'PingFang TC', 'PingFang SC', 'Hiragino Sans', 'Microsoft JhengHei', 'Microsoft YaHei', 'Malgun Gothic', 'Droid Sans Fallback', sans-serif" font-weight="700" font-size="{:.2}" fill="{}">{}</text>"#,
            w * 0.5,
            cta_y,
            cta_pt,
            theme.accent,
            xml_escape(slot.label)
        );
    } else {
        // Dual QR codes neatly side-by-side on Portrait or Square Counter Card
        let avail_for_qr_block = (h - pad_outer - 12.0 - cy).max(115.0);
        let pair_gap = if is_square { 18.0f32 } else { 16.0f32 };
        let slot_w = if is_square { 128.0f32 } else { 112.0f32 };
        let pair_w = 2.0 * slot_w + pair_gap;
        let pair_left = (w - pair_w) * 0.5;

        let (pt0, lines0) = fit_qr_label_lines(slots[0].label, slot_w, 11.2, 8.8);
        let (pt1, lines1) = fit_qr_label_lines(slots[1].label, slot_w, 11.2, 8.8);
        let used_pt = pt0.min(pt1);
        let line_h = used_pt * 1.22;
        let max_label_h = (lines0.len().max(lines1.len()) as f32) * line_h;
        let qr_sz = (avail_for_qr_block - 14.0 - max_label_h)
            .min(slot_w - 4.0)
            .clamp(78.0, if is_square { 116.0 } else { 106.0 });

        let block_h = qr_sz + 14.0 + max_label_h;
        let avail_bottom = h - pad_outer - 12.0;
        let qr_y = (cy + ((avail_bottom - cy - block_h) * 0.42).max(6.0)).max(cy + 6.0);

        // Subtle vertical divider between the two QR columns
        let div_x = w * 0.5;
        let _ = write!(
            svg,
            r#"<line x1="{:.2}" y1="{:.2}" x2="{:.2}" y2="{:.2}" stroke="{}" stroke-width="1.0"/>"#,
            div_x,
            qr_y + 4.0,
            div_x,
            qr_y + block_h - 2.0,
            theme.header_border
        );

        let all_lines = [&lines0, &lines1];
        for (idx, slot) in slots.iter().take(2).enumerate() {
            let sx = pair_left + (idx as f32) * (slot_w + pair_gap);
            let scx = sx + slot_w * 0.5;
            let qx = scx - qr_sz * 0.5;
            render_qr_slot_svg(&mut svg, slot, qx, qr_y, qr_sz, theme.ink);

            let mut ly = qr_y + qr_sz + 14.0;
            for line in all_lines[idx] {
                let _ = write!(
                    svg,
                    r#"<text x="{:.2}" y="{:.2}" text-anchor="middle" font-family="Inter, 'Noto Sans CJK TC', 'Noto Sans CJK SC', 'Noto Sans CJK JP', 'Noto Sans CJK KR', 'PingFang TC', 'PingFang SC', 'Hiragino Sans', 'Microsoft JhengHei', 'Microsoft YaHei', 'Malgun Gothic', 'Droid Sans Fallback', sans-serif" font-weight="700" font-size="{:.2}" fill="{}">{}</text>"#,
                    scx,
                    ly + used_pt * 0.85,
                    used_pt,
                    theme.accent,
                    xml_escape(line)
                );
                ly += line_h;
            }

            hotspots.push(PosterEditHotspot {
                kind: slot.kind.to_string(),
                x_pt: sx - 2.0,
                y_pt: qr_y - 4.0,
                width_pt: slot_w + 4.0,
                height_pt: block_h + 8.0,
            });
        }
    }

    if is_demo {
        render_demo_watermark_overlay(&mut svg, w, h);
    }

    svg.push_str("</svg>");
    Ok((svg, hotspots))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_review(author_name: &str, published_at: &str) -> Review {
        Review {
            id: 1,
            platform: "google_maps".to_string(),
            is_demo: false,
            external_uid: "ext_1".to_string(),
            author_name: author_name.to_string(),
            rating: 5.0,
            original_text: "Siamo entrate nel negozio Ceramiche d'Arte.".to_string(),
            translated_text: None,
            owner_reply_text: None,
            owner_reply_at: None,
            published_at: published_at.to_string(),
            raw_time_label: String::new(),
            detected_lang: "it".to_string(),
            lang_overridden: false,
            word_count: 7,
            char_count: 43,
            captured_at: "2026-01-01T00:00:00Z".to_string(),
        }
    }

    #[test]
    fn date_stays_inline_when_name_and_date_fit() {
        let rev = sample_review("Luca", "2025-10-19T10:00:00Z");
        let layout = SelectionLayout::default();
        let card = prepare_review_card(&rev, 240.0, 10.0, &layout, "it");
        assert!(!card.date_under_name);

        let mut svg = String::new();
        let theme = theme_for(Platform::GoogleMaps);
        draw_review_card_svg(&mut svg, &theme, &card, 0.0, 0.0, 240.0, 10.0, "it", 0, false, true);
        assert!(svg.contains(r#"text-anchor="end""#));
    }

    #[test]
    fn date_moves_under_name_when_they_would_overlap() {
        let rev = sample_review("Track NoveZeroNove", "2019-04-21T10:00:00Z");
        let layout = SelectionLayout::default();
        let narrow_card = prepare_review_card(&rev, 145.0, 10.0, &layout, "it");
        assert!(narrow_card.date_under_name);

        let short_rev = sample_review("Li", "2019-04-21T10:00:00Z");
        let inline_card = prepare_review_card(&short_rev, 145.0, 10.0, &layout, "it");
        assert!(!inline_card.date_under_name);
        assert!(narrow_card.card_height_pt > inline_card.card_height_pt);

        let mut svg = String::new();
        let theme = theme_for(Platform::GoogleMaps);
        draw_review_card_svg(
            &mut svg,
            &theme,
            &narrow_card,
            10.0,
            10.0,
            145.0,
            10.0,
            "it",
            0,
            false,
            true,
        );
        // Stacked date is left-aligned (not text-anchor="end")
        assert!(!svg.contains(r#"text-anchor="end""#));
        assert!(svg.contains(&narrow_card.date_label));
    }

    #[test]
    fn edit_hotspots_emitted_for_all_templates_and_qr_card() {
        let profile = StoreProfile {
            platform: "google_maps".to_string(),
            mode: "live".to_string(),
            store_name: "Ceramiche d'Arte".to_string(),
            store_subtitle: "Via Roma 14 · Matera".to_string(),
            store_subscript: String::new(),
            overall_rating: 4.9,
            total_review_count: 120,
            review_qr_url: "https://g.page/r/example/review".to_string(),
            read_reviews_qr_url: "https://maps.google.com/?q=Ceramiche+d+Arte+Matera".to_string(),
            poster_locale: "it".to_string(),
            source_label: "Live".to_string(),
            captured_at: "2026-01-01T00:00:00Z".to_string(),
            has_live_reviews: true,
            live_review_count: 1,
            demo_review_count: 0,
        };
        let reviews = vec![sample_review("Anna Musumeci", "2025-10-19T10:00:00Z")];

        for (template, orientation, show_qr) in [
            ("classic_grid", "portrait", true),
            ("classic_grid", "landscape", true),
            ("classic_grid", "portrait", false),
            ("split_sidebar", "portrait", true),
            ("split_sidebar", "landscape", false),
        ] {
            let layout = SelectionLayout {
                template: template.to_string(),
                orientation: orientation.to_string(),
                show_qr_on_main: show_qr,
                ..SelectionLayout::default()
            };
            let res = render_poster_and_qr_svgs(&profile, &reviews, &layout).unwrap();
            assert!(
                res.main_edit_hotspots.iter().any(|h| h.kind == "store_info" && h.width_pt > 20.0 && h.height_pt > 10.0),
                "missing store_info hotspot for {template}/{orientation}/qr={show_qr}"
            );
            let has_qr = res.main_edit_hotspots.iter().any(|h| h.kind == "qr_url" && h.width_pt > 20.0 && h.height_pt > 20.0);
            assert_eq!(has_qr, show_qr, "qr_url hotspot mismatch for {template}/{orientation}/qr={show_qr}");
            assert!(res.qr_card_edit_hotspots.iter().any(|h| h.kind == "store_info"));
            assert!(res.qr_card_edit_hotspots.iter().any(|h| h.kind == "qr_url"));
        }
    }

    #[test]
    fn dual_and_optional_qr_combinations_fit_neatly_across_templates_and_orientations() {
        let profile = StoreProfile {
            platform: "google_maps".to_string(),
            mode: "live".to_string(),
            store_name: "Bottega del Caffè & Gelato".to_string(),
            store_subtitle: "Via Roma 14 · Firenze".to_string(),
            store_subscript: String::new(),
            overall_rating: 4.8,
            total_review_count: 214,
            review_qr_url: "https://g.page/r/BottegaDemo/review".to_string(),
            read_reviews_qr_url: "https://maps.google.com/?q=Bottega+del+Caffe+Firenze".to_string(),
            poster_locale: "en".to_string(),
            source_label: "Live".to_string(),
            captured_at: "2026-01-01T00:00:00Z".to_string(),
            has_live_reviews: true,
            live_review_count: 3,
            demo_review_count: 0,
        };
        let reviews = vec![
            sample_review("Elena Vance", "2025-11-17T10:00:00Z"),
            sample_review("Marcus Lindholm", "2025-10-29T10:00:00Z"),
            sample_review("David Chen", "2025-12-03T10:00:00Z"),
        ];

        for template in ["classic_grid", "split_sidebar", "spotlight_hero"] {
            for orientation in ["portrait", "landscape"] {
                for (show_leave, show_read) in [
                    (false, false),
                    (true, false),
                    (false, true),
                    (true, true),
                ] {
                    let layout = SelectionLayout {
                        template: template.to_string(),
                        orientation: orientation.to_string(),
                        show_qr_on_main: show_leave,
                        show_read_qr_on_main: show_read,
                        ..SelectionLayout::default()
                    };
                    let res = render_poster_and_qr_svgs(&profile, &reviews, &layout).unwrap();
                    assert!(
                        res.fit_report.fits_on_single_page,
                        "Expected single-page fit for {template}/{orientation}/leave={show_leave}/read={show_read}"
                    );

                    let has_leave_hotspot = res
                        .main_edit_hotspots
                        .iter()
                        .any(|h| h.kind == "qr_url" && h.width_pt > 20.0 && h.height_pt > 20.0);
                    let has_read_hotspot = res
                        .main_edit_hotspots
                        .iter()
                        .any(|h| h.kind == "read_qr_url" && h.width_pt > 20.0 && h.height_pt > 20.0);
                    assert_eq!(
                        has_leave_hotspot, show_leave,
                        "leave QR hotspot mismatch for {template}/{orientation}/leave={show_leave}/read={show_read}"
                    );
                    assert_eq!(
                        has_read_hotspot, show_read,
                        "read QR hotspot mismatch for {template}/{orientation}/leave={show_leave}/read={show_read}"
                    );

                    // Verify non-overlapping hotspots when both QRs are shown
                    if show_leave && show_read {
                        let leave_h = res.main_edit_hotspots.iter().find(|h| h.kind == "qr_url").unwrap();
                        let read_h = res.main_edit_hotspots.iter().find(|h| h.kind == "read_qr_url").unwrap();
                        let horiz_overlap = leave_h.x_pt + leave_h.width_pt - 4.0 > read_h.x_pt
                            && read_h.x_pt + read_h.width_pt - 4.0 > leave_h.x_pt;
                        let vert_overlap = leave_h.y_pt + leave_h.height_pt - 4.0 > read_h.y_pt
                            && read_h.y_pt + read_h.height_pt - 4.0 > leave_h.y_pt;
                        assert!(
                            !(horiz_overlap && vert_overlap),
                            "Dual QR hotspots overlapped in {template}/{orientation}: leave={leave_h:?}, read={read_h:?}"
                        );

                        assert!(res.main_poster_svg.contains("Leave us a review"));
                        assert!(res.main_poster_svg.contains("Read our reviews"));
                        assert!(res.standalone_qr_svg.contains("Leave us a review"));
                        assert!(res.standalone_qr_svg.contains("Read our reviews"));
                        assert!(res.qr_card_edit_hotspots.iter().any(|h| h.kind == "qr_url"));
                        assert!(res.qr_card_edit_hotspots.iter().any(|h| h.kind == "read_qr_url"));
                    } else if show_read {
                        assert!(!res.main_poster_svg.contains("Leave us a review"));
                        assert!(res.main_poster_svg.contains("Read our reviews"));
                        assert!(res.standalone_qr_svg.contains("Read our reviews"));
                        assert!(res.qr_card_edit_hotspots.iter().any(|h| h.kind == "read_qr_url"));
                    } else if show_leave {
                        assert!(res.main_poster_svg.contains("Leave us a review"));
                        assert!(!res.main_poster_svg.contains("Read our reviews"));
                    } else {
                        assert!(!res.main_poster_svg.contains("Leave us a review"));
                        assert!(!res.main_poster_svg.contains("Read our reviews"));
                        // Standalone QR card still falls back to Leave us a review when main poster hides both
                        assert!(res.standalone_qr_svg.contains("Leave us a review"));
                    }
                }
            }
        }
    }

    #[test]
    fn chinese_reviews_wrap_strictly_inside_card_and_export_pdf() {
        let zh_body = "介紹當地洞穴居住的環境的博物館。最上層是廚房再下一層地窖裡面的儲水間，再下一層畜牧養殖家去的樓層。最後是釀酒的最深地窖。居住洞穴大部分都由上往下層挖鑿，環境裡面其實相當潮濕。";
        let mut rev = sample_review("Je ming 振銘", "2025-01-26T10:00:00Z");
        rev.original_text = zh_body.to_string();
        rev.detected_lang = "zh".to_string();

        let layout = SelectionLayout::default();
        let card_w = 240.0f32;
        let font_pt = 10.0f32;
        let pad_x = (font_pt * 1.15).clamp(10.0, 20.0);
        let inner_w = card_w - 2.0 * pad_x;

        let prepared = prepare_review_card(&rev, card_w, font_pt, &layout, "it");
        // Verbatim preservation: zero dropped or altered characters
        assert_eq!(prepared.body_lines.concat(), zh_body);
        assert!(
            prepared.body_lines.len() >= 5,
            "Expected unspaced Chinese paragraph to wrap onto >= 5 lines inside 240pt card, got {:?}",
            prepared.body_lines
        );
        for line in &prepared.body_lines {
            // Every fullwidth character occupies 1.0 * font_pt; ensure line never overflows inner_w
            let real_cjk_w = (line.chars().count() as f32) * font_pt;
            assert!(
                real_cjk_w <= inner_w + 0.5,
                "Chinese line overflowed inner_w ({inner_w}pt): {real_cjk_w}pt for '{line}'"
            );
            let first_ch = line.chars().next().unwrap();
            assert!(
                !is_cjk_no_line_start(first_ch),
                "Line should not start with closing punctuation: '{line}'"
            );
        }

        // Verify full poster SVG + vector PDF export with system CJK font fallback
        let profile = StoreProfile {
            platform: "google_maps".to_string(),
            mode: "live".to_string(),
            store_name: "Casa Grotta".to_string(),
            store_subtitle: "Matera".to_string(),
            store_subscript: String::new(),
            overall_rating: 4.9,
            total_review_count: 360,
            review_qr_url: "https://g.page/r/example/review".to_string(),
            read_reviews_qr_url: "https://maps.google.com/?q=Casa+Grotta".to_string(),
            poster_locale: "it".to_string(),
            source_label: "Live".to_string(),
            captured_at: "2026-01-01T00:00:00Z".to_string(),
            has_live_reviews: true,
            live_review_count: 1,
            demo_review_count: 0,
        };
        let rendered = render_poster_and_qr_svgs(&profile, &[rev], &layout).unwrap();
        let pdf_bytes = crate::pdf_export::convert_svg_to_vector_pdf(&rendered.main_poster_svg).unwrap();
        assert!(pdf_bytes.starts_with(b"%PDF-"));
    }

    #[test]
    fn superscript_and_subscript_adapt_multiline_and_reclaim_space_when_empty() {
        let base_profile = StoreProfile {
            platform: "google_maps".to_string(),
            mode: "live".to_string(),
            store_name: "Casa Grotta del Casalnuovo".to_string(),
            store_subtitle: String::new(),
            store_subscript: String::new(),
            overall_rating: 4.9,
            total_review_count: 360,
            review_qr_url: "https://g.page/r/example/review".to_string(),
            read_reviews_qr_url: "https://maps.google.com/?q=Casa+Grotta".to_string(),
            poster_locale: "it".to_string(),
            source_label: "Live".to_string(),
            captured_at: "2026-01-01T00:00:00Z".to_string(),
            has_live_reviews: true,
            live_review_count: 2,
            demo_review_count: 0,
        };
        let mut rich_profile = base_profile.clone();
        rich_profile.store_subtitle =
            "Museo della Cultura Contadina · Sassi di Matera Patrimonio UNESCO".to_string();
        rich_profile.store_subscript =
            "Via Casalnuovo 34, Sasso Caveoso — Matera (MT)\nAperto tutti i giorni 9:30–19:30 · Visite guidate multilingua\nInfo & prenotazioni: www.casagrotta.example · Tel. +39 0835 000000"
                .to_string();

        let reviews = vec![
            sample_review("Anna Musumeci", "2025-10-19T10:00:00Z"),
            sample_review("Marco Bellini", "2025-11-12T10:00:00Z"),
        ];

        // 1. Verify measure_store_info_block places superscript beside pill & grows cleanly for multiline
        let m_empty = measure_store_info_block(
            &base_profile,
            Platform::GoogleMaps,
            320.0,
            8.5,
            9.0,
            18.0,
            9.0,
            3,
        );
        let m_rich = measure_store_info_block(
            &rich_profile,
            Platform::GoogleMaps,
            320.0,
            8.5,
            9.0,
            18.0,
            9.0,
            3,
        );
        assert!(m_empty.sup_lines.is_empty());
        assert!(m_empty.sub_lines.is_empty());
        assert!(m_rich.sup_beside_pill, "Superscript must sit right of platform pill");
        assert!(m_rich.sup_lines.len() >= 2, "Long superscript should wrap onto multiple lines beside pill");
        assert!(m_rich.sub_lines.len() >= 2, "Multiline subscript should wrap/split onto >= 2 lines");
        assert!(
            m_rich.total_h > m_empty.total_h + 24.0,
            "Empty superscript/subscript should reclaim >24pt: rich={} empty={}",
            m_rich.total_h,
            m_empty.total_h
        );

        // 2. Across Portrait & Landscape (with QR and without QR) and Split Sidebar, verify both render
        //    cleanly and empty fields leave more available space for review cards than multiline fields
        for (template, orientation, show_qr) in [
            ("classic_grid", "portrait", true),
            ("classic_grid", "landscape", true),
            ("classic_grid", "portrait", false),
            ("classic_grid", "landscape", false),
            ("split_sidebar", "portrait", true),
            ("split_sidebar", "landscape", true),
        ] {
            let layout = SelectionLayout {
                template: template.to_string(),
                orientation: orientation.to_string(),
                show_qr_on_main: show_qr,
                ..SelectionLayout::default()
            };
            let res_empty = render_poster_and_qr_svgs(&base_profile, &reviews, &layout).unwrap();
            let res_rich = render_poster_and_qr_svgs(&rich_profile, &reviews, &layout).unwrap();

            assert!(res_empty.fit_report.fits_on_single_page);
            assert!(res_rich.fit_report.fits_on_single_page);
            assert!(res_rich.main_poster_svg.contains("Museo della Cultura Contadina"));
            assert!(res_rich.main_poster_svg.contains("Via Casalnuovo 34"));

            if template == "split_sidebar" {
                assert!(
                    res_empty.cards_region.embedded_store_card_h_pt
                        < res_rich.cards_region.embedded_store_card_h_pt - 20.0,
                    "Sidebar store card should shrink when superscript/subscript are empty ({orientation})"
                );
            } else {
                assert!(
                    res_empty.fit_report.available_height_pt
                        > res_rich.fit_report.available_height_pt + 15.0,
                    "Top header should reclaim vertical space when superscript/subscript are empty in {template}/{orientation}/qr={show_qr}: empty={} rich={}",
                    res_empty.fit_report.available_height_pt,
                    res_rich.fit_report.available_height_pt
                );
            }
        }
    }

    #[test]
    fn qr_url_validation_and_missing_placeholder_across_modes_and_locales() {
        // Valid real-world storefront links
        assert!(is_appropriate_qr_url("https://g.page/r/CQ123456789/review", false));
        assert!(is_appropriate_qr_url("https://maps.app.goo.gl/AbCdEf12345", false));
        assert!(is_appropriate_qr_url(
            "https://www.tripadvisor.it/UserReviewEdit-g187849-d1948273",
            false
        ));
        assert!(is_appropriate_qr_url("https://mybakery.it/reviews", false));

        // Demo URLs: allowed ONLY in Demo Mode, rejected in Live Mode
        assert!(is_appropriate_qr_url(
            "https://g.page/r/BottegaCaffeGelatoDemo/review",
            true
        ));
        assert!(!is_appropriate_qr_url(
            "https://g.page/r/BottegaCaffeGelatoDemo/review",
            false
        ));
        assert!(!is_appropriate_qr_url(
            "https://www.tripadvisor.com/UserReviewEdit-d000000-Osteria_Belvedere_Demo.html",
            false
        ));

        // Empty, broken, local, or dummy URLs: ALWAYS rejected even in Demo Mode
        for bad in [
            "",
            "   ",
            "not-a-link",
            "g.page/r/no-scheme",
            "https://",
            "https://singleword",
            "https://mybestreviews.local",
            "http://localhost:8080/review",
            "http://127.0.0.1/review",
            "https://example.com/review",
            "https://bad..host.com/review",
            "ftp://g.page/r/test",
            "https://g.page/r/has space/review",
        ] {
            assert!(
                !is_appropriate_qr_url(bad, true),
                "Expected '{bad}' to be rejected in demo mode"
            );
            assert!(
                !is_appropriate_qr_url(bad, false),
                "Expected '{bad}' to be rejected in live mode"
            );
        }

        // Verify live profile with 1 valid QR and 1 empty QR renders 1 real QR + 1 missing placeholder
        let profile = StoreProfile {
            platform: "google_maps".to_string(),
            mode: "live".to_string(),
            store_name: "Forno Antico".to_string(),
            store_subtitle: "Pane & Focaccia".to_string(),
            store_subscript: String::new(),
            overall_rating: 4.9,
            total_review_count: 150,
            review_qr_url: "https://g.page/r/FornoAnticoReal/review".to_string(),
            read_reviews_qr_url: String::new(),
            poster_locale: "it".to_string(),
            source_label: "Live".to_string(),
            captured_at: "2026-01-01T00:00:00Z".to_string(),
            has_live_reviews: true,
            live_review_count: 1,
            demo_review_count: 0,
        };
        let reviews = vec![sample_review("Marco", "2026-02-10T10:00:00Z")];
        let layout = SelectionLayout {
            show_qr_on_main: true,
            show_read_qr_on_main: true,
            ..SelectionLayout::default()
        };
        let rendered = render_poster_and_qr_svgs(&profile, &reviews, &layout).unwrap();
        assert!(rendered.main_poster_svg.contains(r#"shape-rendering="crispEdges""#));
        assert!(rendered.main_poster_svg.contains(r#"class="poster-qr-missing""#));
        assert!(rendered.main_poster_svg.contains("MANCANTE"));
        assert!(rendered.standalone_qr_svg.contains(r#"shape-rendering="crispEdges""#));
        assert!(rendered.standalone_qr_svg.contains(r#"class="poster-qr-missing""#));

        // Both SVGs convert cleanly to vector PDF
        let main_pdf = crate::pdf_export::convert_svg_to_vector_pdf(&rendered.main_poster_svg).unwrap();
        let qr_pdf = crate::pdf_export::convert_svg_to_vector_pdf(&rendered.standalone_qr_svg).unwrap();
        assert!(main_pdf.starts_with(b"%PDF-"));
        assert!(qr_pdf.starts_with(b"%PDF-"));
    }
}
