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

/// Measures exact horizontal advance width in points (`pt`) using the bundled Inter TrueType font.
pub fn measure_text_width_pt(text: &str, weight: FontWeight, size_pt: f32) -> f32 {
    let f = match weight {
        FontWeight::Regular => &fonts().regular,
        FontWeight::SemiBold => &fonts().semibold,
        FontWeight::Bold => &fonts().bold,
    };
    // In ab_glyph, PxScale corresponds to pixel height; convert font em-size to ab_glyph scale factor:
    let units_per_em = f.units_per_em().unwrap_or(1000.0);
    let height_unscaled = f.height_unscaled();
    let px_scale = PxScale::from(size_pt * (height_unscaled / units_per_em));
    let scaled = f.as_scaled(px_scale);

    let mut width = 0.0f32;
    let mut prev_glyph = None;
    for ch in text.chars() {
        let gid = scaled.glyph_id(ch);
        if let Some(prev) = prev_glyph {
            width += scaled.kern(prev, gid);
        }
        width += scaled.h_advance(gid);
        prev_glyph = Some(gid);
    }
    // Add 3% safety cushion for subtle cross-engine kerning/subpixel differences
    width * 1.03
}

/// Wraps text deterministically into lines that fit `max_width_pt` WITHOUT ever dropping or truncating a word.
pub fn wrap_text_lines(
    text: &str,
    max_width_pt: f32,
    weight: FontWeight,
    size_pt: f32,
) -> Vec<String> {
    let safe_max = max_width_pt.max(36.0);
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
        for word in trimmed_p.split_whitespace() {
            let candidate = if current.is_empty() {
                word.to_string()
            } else {
                format!("{} {}", current, word)
            };

            if measure_text_width_pt(&candidate, weight, size_pt) <= safe_max {
                current = candidate;
            } else {
                if !current.is_empty() {
                    lines.push(current);
                }
                // If an individual unbroken token (e.g. a very long URL) exceeds `safe_max`, break it by character
                if measure_text_width_pt(word, weight, size_pt) > safe_max {
                    let mut chunk = String::new();
                    for ch in word.chars() {
                        let next_c = format!("{}{}", chunk, ch);
                        if !chunk.is_empty()
                            && measure_text_width_pt(&next_c, weight, size_pt) > safe_max
                        {
                            lines.push(chunk);
                            chunk = ch.to_string();
                        } else {
                            chunk = next_c;
                        }
                    }
                    current = chunk;
                } else {
                    current = word.to_string();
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
    if code.is_empty() || code == "und" {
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
                r##"<rect width="18" height="12" fill="#006C35"/><rect x="3.5" y="8.2" width="11" height="1.2" rx="0.6" fill="#FFFFFF"/><text x="9" y="6.8" text-anchor="middle" font-family="Inter" font-weight="700" font-size="4.8" fill="#FFFFFF">AR</text>"##,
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
        other => {
            let short = other
                .chars()
                .take(2)
                .collect::<String>()
                .to_uppercase();
            let _ = write!(
                svg,
                r##"<rect width="18" height="12" fill="#F1F5F9"/><text x="9" y="8.2" text-anchor="middle" font-family="Inter" font-weight="700" font-size="6.3" fill="#475569">{}</text>"##,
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

/// Renders a crisp vector QR code inside `(x, y, box_size, box_size)`.
fn render_vector_qr_svg(svg: &mut String, url: &str, x: f32, y: f32, box_size: f32, dark_color: &str) {
    let target = if url.trim().is_empty() {
        "https://mybestreviews.local"
    } else {
        url.trim()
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

    let Ok(code) = QrCode::with_error_correction_level(target.as_bytes(), EcLevel::M) else {
        return;
    };
    let width = code.width();
    if width == 0 {
        return;
    }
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
    let text_w = measure_text_width_pt(label, FontWeight::Bold, font_pt);
    let dot_r = font_pt * 0.34;
    let pad_x = font_pt * 0.7;
    let pill_h = font_pt * 1.78;
    let pill_w = pad_x * 2.0 + dot_r * 2.4 + text_w;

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
        r#"<text x="{:.2}" y="{:.2}" font-family="Inter" font-weight="700" font-size="{:.2}" fill="{}">{}</text>"#,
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
                r#"<text x="{:.2}" y="{:.2}" font-family="Inter" font-weight="700" font-size="{:.2}" fill="{}">{}</text>"#,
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
            r#"<text x="{:.2}" y="{:.2}" font-family="Inter" font-weight="400" font-size="{:.2}" fill="{}">{}</text>"#,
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
                r#"<text x="{:.2}" y="{:.2}" font-family="Inter" font-weight="700" font-size="{:.2}" fill="{}">{}</text>"#,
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
            r#"<text x="{:.2}" y="{:.2}" font-family="Inter" font-weight="700" font-size="{:.2}" fill="{}">{}</text>"#,
            x + pad_x,
            cy + author_font * 0.84,
            author_font,
            theme.ink,
            xml_escape(&card.author_lines[0])
        );
        if !card.date_label.trim().is_empty() {
            let _ = write!(
                svg,
                r#"<text x="{:.2}" y="{:.2}" text-anchor="end" font-family="Inter" font-weight="400" font-size="{:.2}" fill="{}">{}</text>"#,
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
    if show_language_flags && card.review.detected_lang != "und" {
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
                r#"<text x="{:.2}" y="{:.2}" font-family="Inter" font-weight="400" font-size="{:.2}" fill="{}">{}</text>"#,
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
            r#"<text x="{:.2}" y="{:.2}" font-family="Inter" font-weight="600" font-size="{:.2}" fill="{}">[{}]</text>"#,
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
            r#"<text x="{:.2}" y="{:.2}" font-family="Inter" font-weight="700" font-size="{:.2}" fill="{}">{}</text>"#,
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
                r#"<text x="{:.2}" y="{:.2}" font-family="Inter" font-weight="400" font-size="{:.2}" fill="{}">{}</text>"#,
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

struct CompactSidebarMetrics {
    pad: f32,
    inner_w: f32,
    pill_pt: f32,
    pill_h: f32,
    title_pt: f32,
    title_lines: Vec<String>,
    sub_pt: f32,
    sub_lines: Vec<String>,
    big_num_pt: f32,
    icon_sz: f32,
    based_pt: f32,
    based_lines: Vec<String>,
    inline_stars: bool,
    num_w: f32,
    score_box_h: f32,
    show_qr: bool,
    scan_pt: f32,
    qr_sz: f32,
    total_h: f32,
}

fn measure_compact_sidebar_card(
    profile: &StoreProfile,
    platform: Platform,
    locale: &str,
    card_w: f32,
    h_scale: f32,
    show_qr: bool,
) -> CompactSidebarMetrics {
    let pad = 13.0f32;
    let inner_w = (card_w - 2.0 * pad).max(90.0);

    let pill_pt = (8.2 * h_scale).clamp(7.4, 9.6);
    let pill_h = pill_pt * 1.78;

    let title_pt = (13.8 * h_scale).clamp(11.5, 18.0);
    let title_lines = wrap_text_lines(&profile.store_name, inner_w, FontWeight::Bold, title_pt);

    let sub_pt = (8.4 * h_scale).clamp(7.5, 10.0);
    let sub_lines: Vec<String> = if !profile.store_subtitle.trim().is_empty() {
        wrap_text_lines(&profile.store_subtitle, inner_w, FontWeight::Regular, sub_pt)
            .into_iter()
            .take(3)
            .collect()
    } else {
        Vec::new()
    };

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

    let mut total_h = 24.0 + pill_h + 8.0 + (title_lines.len() as f32) * (title_pt * 1.20);
    if !sub_lines.is_empty() {
        total_h += 2.5 + (sub_lines.len() as f32) * (sub_pt * 1.28);
    }
    total_h += 9.0 + score_box_h;

    let (scan_pt, qr_sz) = if show_qr {
        let strings = get_poster_strings(locale);
        let mut s_pt = (9.2 * h_scale).clamp(8.0, 11.0);
        let s_w = measure_text_width_pt(strings.scan_title, FontWeight::Bold, s_pt);
        if s_w > inner_w {
            s_pt = (s_pt * (inner_w / s_w)).max(7.2);
        }
        let q_sz = (inner_w * 0.62).clamp(64.0, 112.0);
        total_h += 12.0 + s_pt + 5.5 + q_sz + 13.0;
        (s_pt, q_sz)
    } else {
        total_h += 12.0;
        (0.0, 0.0)
    };

    CompactSidebarMetrics {
        pad,
        inner_w,
        pill_pt,
        pill_h,
        title_pt,
        title_lines,
        sub_pt,
        sub_lines,
        big_num_pt,
        icon_sz,
        based_pt,
        based_lines,
        inline_stars,
        num_w,
        score_box_h,
        show_qr,
        scan_pt,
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
    show_qr: bool,
) -> (f32, Vec<PosterEditHotspot>) {
    let m = measure_compact_sidebar_card(profile, platform, locale, card_w, h_scale, show_qr);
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
    let _ = render_platform_pill_svg(svg, theme, x + m.pad, cy, m.pill_pt);
    cy += m.pill_h + 8.0;

    let title_y_start = cy;
    for tl in &m.title_lines {
        let _ = write!(
            svg,
            r#"<text x="{:.2}" y="{:.2}" font-family="Inter" font-weight="700" font-size="{:.2}" fill="{}">{}</text>"#,
            x + m.pad,
            cy + m.title_pt * 0.84,
            m.title_pt,
            theme.ink,
            xml_escape(tl)
        );
        cy += m.title_pt * 1.20;
    }

    if !m.sub_lines.is_empty() {
        cy += 2.5;
        for sl in &m.sub_lines {
            let _ = write!(
                svg,
                r#"<text x="{:.2}" y="{:.2}" font-family="Inter" font-weight="400" font-size="{:.2}" fill="{}">{}</text>"#,
                x + m.pad,
                cy + m.sub_pt * 0.84,
                m.sub_pt,
                theme.ink_muted,
                xml_escape(sl)
            );
            cy += m.sub_pt * 1.28;
        }
    }
    hotspots.push(PosterEditHotspot {
        kind: "store_info".to_string(),
        x_pt: x + m.pad - 3.0,
        y_pt: title_y_start - 3.0,
        width_pt: m.inner_w + 6.0,
        height_pt: (cy - title_y_start).max(m.title_pt) + 6.0,
    });

    cy += 9.0;
    let box_x = x + m.pad;
    let _ = write!(
        svg,
        r#"<rect x="{:.2}" y="{:.2}" width="{:.2}" height="{:.2}" rx="8" fill="{}"/>"#,
        box_x, cy, m.inner_w, m.score_box_h, theme.accent_soft
    );

    let mut by = cy + 8.0;
    let _ = write!(
        svg,
        r#"<text x="{:.2}" y="{:.2}" font-family="Inter" font-weight="700" font-size="{:.2}" fill="{}">{:.1}</text>"#,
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
            r#"<text x="{:.2}" y="{:.2}" font-family="Inter" font-weight="600" font-size="{:.2}" fill="{}">{}</text>"#,
            box_x + 9.0,
            by + m.based_pt * 0.85,
            m.based_pt,
            theme.ink_muted,
            xml_escape(bl)
        );
        by += m.based_pt * 1.28;
    }

    if m.show_qr {
        let strings = get_poster_strings(locale);
        let qr_section_y = cy + m.score_box_h + 12.0;
        let _ = write!(
            svg,
            r#"<text x="{:.2}" y="{:.2}" text-anchor="middle" font-family="Inter" font-weight="700" font-size="{:.2}" fill="{}">{}</text>"#,
            x + card_w * 0.5,
            qr_section_y + m.scan_pt * 0.85,
            m.scan_pt,
            theme.ink,
            xml_escape(strings.scan_title)
        );
        let qr_x = x + (card_w - m.qr_sz) * 0.5;
        let qr_y = qr_section_y + m.scan_pt + 5.5;
        render_vector_qr_svg(
            svg,
            &profile.review_qr_url,
            qr_x,
            qr_y,
            m.qr_sz,
            theme.ink,
        );
        hotspots.push(PosterEditHotspot {
            kind: "qr_url".to_string(),
            x_pt: x + m.pad - 3.0,
            y_pt: qr_section_y - 3.0,
            width_pt: m.inner_w + 6.0,
            height_pt: (m.scan_pt + 5.5 + m.qr_sz) + 6.0,
        });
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
    embed_store_card: Option<(&StoreProfile, Platform, f32, bool)>,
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
        if let Some((profile, platform, h_scale, show_qr)) = embed_store_card {
            let eff_cols = cols.min(n + 1).max(1);
            let col_w = (area_width_pt - ((eff_cols - 1) as f32) * gap) / (eff_cols as f32);
            measure_compact_sidebar_card(profile, platform, locale, col_w, h_scale, show_qr).total_h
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
                r##"<text x="{:.1}" y="{:.1}" transform="rotate(-24 {:.1} {:.1})" font-family="Inter" font-weight="700" font-size="22" fill="#B91C1C" letter-spacing="2">DEMO MODE · SAMPLE REVIEWS</text>"##,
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
        r##"<g pointer-events="none"><rect x="{:.1}" y="{:.1}" width="{:.1}" height="{:.1}" rx="8.5" fill="#FEF2F2" stroke="#DC2626" stroke-width="1.1"/><text x="{:.1}" y="{:.1}" text-anchor="middle" font-family="Inter" font-weight="700" font-size="8.6" fill="#B91C1C">DEMO MODE — FAKE SAMPLE DATA</text></g>"##,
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
    let strings = get_poster_strings(locale);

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
    } else if !layout.show_qr_on_main {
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

        let title_pt = if is_landscape {
            (16.0 * h_scale).clamp(13.0, 21.0)
        } else {
            (15.2 * h_scale).clamp(12.5, 20.0)
        };
        let title_lines: Vec<String> = wrap_text_lines(&profile.store_name, left_text_max_w, FontWeight::Bold, title_pt)
            .into_iter()
            .take(2)
            .collect();

        let pill_pt = (7.7 * h_scale).clamp(7.0, 9.2);
        let pill_h = pill_pt * 1.78;
        let pill_w = measure_text_width_pt(platform.display_name(), FontWeight::Bold, pill_pt)
            + pill_pt * 2.25;
        let sub_pt = (8.4 * h_scale).clamp(7.5, 10.0);
        let sub_trimmed = profile.store_subtitle.trim();
        let sub_inline_avail = left_text_max_w - pill_w - 8.0;
        let (sub_inline, sub_lines): (bool, Vec<String>) = if sub_trimmed.is_empty() {
            (true, Vec::new())
        } else if sub_inline_avail >= 90.0
            && measure_text_width_pt(sub_trimmed, FontWeight::Regular, sub_pt) <= sub_inline_avail
        {
            (true, vec![sub_trimmed.to_string()])
        } else {
            (
                false,
                wrap_text_lines(sub_trimmed, left_text_max_w, FontWeight::Regular, sub_pt)
                    .into_iter()
                    .take(2)
                    .collect(),
            )
        };

        let title_block_h = (title_lines.len() as f32) * (title_pt * 1.15);
        let meta_block_h = if sub_inline || sub_lines.is_empty() {
            pill_h
        } else {
            pill_h + 3.5 + (sub_lines.len() as f32) * (sub_pt * 1.25)
        };
        let left_content_h = title_block_h + 4.5 + meta_block_h;
        let pad_y = (8.5 * h_scale).clamp(7.0, 12.0);
        let hdr_h = (left_content_h + 2.0 * pad_y)
            .max(score_box_h + 14.0)
            .clamp(52.0, 120.0);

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

        // Vertically centered left stack (Store Name + Platform pill & Subtitle)
        let left_stack_top = hy + (hdr_h - left_content_h) * 0.5;
        let mut ly = left_stack_top;
        for tl in &title_lines {
            let _ = write!(
                svg,
                r#"<text x="{:.2}" y="{:.2}" font-family="Inter" font-weight="700" font-size="{:.2}" fill="{}">{}</text>"#,
                lx,
                ly + title_pt * 0.84,
                title_pt,
                theme.ink,
                xml_escape(tl)
            );
            ly += title_pt * 1.15;
        }
        ly += 4.5;
        let _ = render_platform_pill_svg(&mut svg, &theme, lx, ly, pill_pt);
        if sub_inline {
            if let Some(first_sub) = sub_lines.first() {
                let _ = write!(
                    svg,
                    r#"<text x="{:.2}" y="{:.2}" font-family="Inter" font-weight="400" font-size="{:.2}" fill="{}">{}</text>"#,
                    lx + pill_w + 8.0,
                    ly + pill_h * 0.5 + sub_pt * 0.34,
                    sub_pt,
                    theme.ink_muted,
                    xml_escape(first_sub)
                );
            }
        } else {
            ly += pill_h + 3.5;
            for sl in &sub_lines {
                let _ = write!(
                    svg,
                    r#"<text x="{:.2}" y="{:.2}" font-family="Inter" font-weight="400" font-size="{:.2}" fill="{}">{}</text>"#,
                    lx,
                    ly + sub_pt * 0.84,
                    sub_pt,
                    theme.ink_muted,
                    xml_escape(sl)
                );
                ly += sub_pt * 1.25;
            }
        }
        main_edit_hotspots.push(PosterEditHotspot {
            kind: "store_info".to_string(),
            x_pt: lx - 4.0,
            y_pt: left_stack_top - 3.0,
            width_pt: left_text_max_w + 8.0,
            height_pt: left_content_h + 6.0,
        });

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
            r#"<text x="{:.2}" y="{:.2}" font-family="Inter" font-weight="700" font-size="{:.2}" fill="{}">{:.1}</text>"#,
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
            r#"<text x="{:.2}" y="{:.2}" font-family="Inter" font-weight="600" font-size="{:.2}" fill="{}">{}</text>"#,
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
        let hdr_w = page_w - 2.0 * margin;
        let base_hdr_h = if is_landscape { 100.0 } else { 126.0 };
        let hdr_h = (base_hdr_h * h_scale).clamp(86.0, 178.0);
        let hx = margin;
        let hy = margin;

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
            hdr_h - 28.0,
            theme.accent
        );

        let based_str = format_based_on_reviews(profile.total_review_count, platform, locale);

        if !is_landscape {
            // Portrait Top Header: Stacked Left Column (Full-width Store Title + Inline Score Bar below) + Compact Right QR Column
            let scan_pt = 8.4f32;
            let scan_w = measure_text_width_pt(strings.scan_title, FontWeight::Bold, scan_pt);
            let qr_sz = (hdr_h - 36.0).clamp(52.0, 96.0);
            let col_w = qr_sz.max(scan_w).max(88.0) + 16.0;
            let col_cx = hx + hdr_w - 10.0 - col_w * 0.5;
            let label_qr_gap = 4.5f32;
            let stack_h = scan_pt + label_qr_gap + qr_sz;
            let stack_top = hy + (hdr_h - stack_h) * 0.5;
            let _ = write!(
                svg,
                r#"<text x="{:.2}" y="{:.2}" text-anchor="middle" font-family="Inter" font-weight="700" font-size="{:.2}" fill="{}">{}</text>"#,
                col_cx,
                stack_top + scan_pt * 0.85,
                scan_pt,
                theme.ink,
                xml_escape(strings.scan_title)
            );
            let qx = col_cx - qr_sz * 0.5;
            let qy = stack_top + scan_pt + label_qr_gap;
            render_vector_qr_svg(&mut svg, &profile.review_qr_url, qx, qy, qr_sz, theme.ink);
            main_edit_hotspots.push(PosterEditHotspot {
                kind: "qr_url".to_string(),
                x_pt: col_cx - col_w * 0.5,
                y_pt: stack_top - 3.0,
                width_pt: col_w,
                height_pt: stack_h + 6.0,
            });
            let qr_reserved_w = col_w + 14.0;

            let lx = hx + 26.0;
            let left_col_w = (hdr_w - 26.0 - qr_reserved_w - 8.0).max(180.0);
            let title_block_top = hy + (10.0 * h_scale).clamp(8.0, 14.0);
            let mut ly = title_block_top;

            let pill_pt = (8.4 * h_scale).clamp(7.8, 10.0);
            let pill_h = render_platform_pill_svg(&mut svg, &theme, lx, ly, pill_pt);

            if !profile.store_subtitle.trim().is_empty() {
                let pill_label = platform.display_name();
                let pill_w = measure_text_width_pt(pill_label, FontWeight::Bold, pill_pt) + pill_pt * 2.3;
                let sub_pt = (8.8 * h_scale).clamp(8.0, 10.5);
                let sub_avail = (left_col_w - pill_w - 10.0).max(80.0);
                let sub_lines = wrap_text_lines(&profile.store_subtitle, sub_avail, FontWeight::Regular, sub_pt);
                if let Some(first_sub) = sub_lines.first() {
                    let _ = write!(
                        svg,
                        r#"<text x="{:.2}" y="{:.2}" font-family="Inter" font-weight="400" font-size="{:.2}" fill="{}">{}</text>"#,
                        lx + pill_w + 8.0,
                        ly + pill_h * 0.5 + sub_pt * 0.34,
                        sub_pt,
                        theme.ink_muted,
                        xml_escape(first_sub)
                    );
                }
            }
            ly += pill_h + (5.0 * h_scale).clamp(4.0, 8.0);

            let title_pt = (17.5 * h_scale).clamp(14.0, 24.0);
            let title_lines = wrap_text_lines(&profile.store_name, left_col_w, FontWeight::Bold, title_pt);
            for tl in title_lines.iter().take(2) {
                let _ = write!(
                    svg,
                    r#"<text x="{:.2}" y="{:.2}" font-family="Inter" font-weight="700" font-size="{:.2}" fill="{}">{}</text>"#,
                    lx,
                    ly + title_pt * 0.84,
                    title_pt,
                    theme.ink,
                    xml_escape(tl)
                );
                ly += title_pt * 1.15;
            }
            main_edit_hotspots.push(PosterEditHotspot {
                kind: "store_info".to_string(),
                x_pt: lx - 4.0,
                y_pt: title_block_top - 3.0,
                width_pt: left_col_w + 8.0,
                height_pt: (ly - title_block_top).max(title_pt) + 6.0,
            });

            // Bottom Score Strip inside Portrait Header
            let strip_h = (34.0 * h_scale).clamp(28.0, 44.0);
            let strip_y = (hy + hdr_h - strip_h - 10.0).max(ly + 3.0);
            let _ = write!(
                svg,
                r#"<rect x="{:.2}" y="{:.2}" width="{:.2}" height="{:.2}" rx="8" fill="{}"/>"#,
                lx, strip_y, left_col_w, strip_h, theme.accent_soft
            );
            let score_num_pt = (18.5 * h_scale).clamp(15.0, 24.0);
            let _ = write!(
                svg,
                r#"<text x="{:.2}" y="{:.2}" font-family="Inter" font-weight="700" font-size="{:.2}" fill="{}">{:.1}</text>"#,
                lx + 10.0,
                strip_y + strip_h * 0.5 + score_num_pt * 0.34,
                score_num_pt,
                theme.ink,
                profile.overall_rating
            );
            let icon_sz = (12.5 * h_scale).clamp(10.5, 16.0);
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
                r#"<text x="{:.2}" y="{:.2}" font-family="Inter" font-weight="600" font-size="{:.2}" fill="{}">{}</text>"#,
                stars_x + stars_w + 10.0,
                strip_y + strip_h * 0.5 + based_pt * 0.35,
                based_pt,
                theme.ink_muted,
                xml_escape(&based_str)
            );
        } else {
            // Landscape Top Header: Spacious 3-Column Single Row (Store Title | Score Pill | Stacked QR Unit)
            let scan_pt = (8.4 * h_scale).clamp(7.6, 10.5);
            let scan_w = measure_text_width_pt(strings.scan_title, FontWeight::Bold, scan_pt);
            let label_qr_gap = 4.5f32;
            let qr_sz = (hdr_h - scan_pt - label_qr_gap - 16.0).clamp(50.0, 106.0);
            let qr_col_w = qr_sz.max(scan_w) + 12.0;
            let qr_col_cx = hx + hdr_w - 12.0 - qr_col_w * 0.5;
            let stack_h = scan_pt + label_qr_gap + qr_sz;
            let stack_top = hy + (hdr_h - stack_h) * 0.5;

            let _ = write!(
                svg,
                r#"<text x="{:.2}" y="{:.2}" text-anchor="middle" font-family="Inter" font-weight="700" font-size="{:.2}" fill="{}">{}</text>"#,
                qr_col_cx,
                stack_top + scan_pt * 0.85,
                scan_pt,
                theme.ink,
                xml_escape(strings.scan_title)
            );
            let qx = qr_col_cx - qr_sz * 0.5;
            let qy = stack_top + scan_pt + label_qr_gap;
            render_vector_qr_svg(&mut svg, &profile.review_qr_url, qx, qy, qr_sz, theme.ink);
            main_edit_hotspots.push(PosterEditHotspot {
                kind: "qr_url".to_string(),
                x_pt: qr_col_cx - qr_col_w * 0.5,
                y_pt: stack_top - 3.0,
                width_pt: qr_col_w,
                height_pt: stack_h + 6.0,
            });

            let qr_reserved_w = 12.0 + qr_col_w + 16.0;

            let score_num_pt = (26.0 * h_scale).clamp(20.0, 36.0);
            let icon_sz = (13.8 * h_scale).clamp(11.0, 18.0);
            let stars_w = 5.0 * icon_sz + 4.0 * (icon_sz * 0.22);
            let based_pt = (8.3 * h_scale).clamp(7.5, 10.0);
            let based_w = measure_text_width_pt(&based_str, FontWeight::SemiBold, based_pt);
            let score_block_w = score_num_pt * 1.65 + stars_w.max(based_w) + 28.0;

            let left_text_max_w = (hdr_w - 34.0 - qr_reserved_w - score_block_w - 16.0).max(160.0);

            let lx = hx + 28.0;
            let mut ly = hy + (12.0 * h_scale).clamp(9.0, 16.0);
            let pill_h = render_platform_pill_svg(&mut svg, &theme, lx, ly, (8.8 * h_scale).clamp(8.0, 10.5));
            ly += pill_h + (6.0 * h_scale).clamp(4.0, 9.0);

            let title_block_top = ly;
            let title_pt = (18.0 * h_scale).clamp(14.0, 25.0);
            let title_lines = wrap_text_lines(&profile.store_name, left_text_max_w, FontWeight::Bold, title_pt);
            for tl in title_lines.iter().take(2) {
                let _ = write!(
                    svg,
                    r#"<text x="{:.2}" y="{:.2}" font-family="Inter" font-weight="700" font-size="{:.2}" fill="{}">{}</text>"#,
                    lx,
                    ly + title_pt * 0.84,
                    title_pt,
                    theme.ink,
                    xml_escape(tl)
                );
                ly += title_pt * 1.16;
            }
            if !profile.store_subtitle.trim().is_empty() && ly + 11.0 < hy + hdr_h - 6.0 {
                let sub_pt = (9.6 * h_scale).clamp(8.5, 11.5);
                let sub_lines = wrap_text_lines(&profile.store_subtitle, left_text_max_w, FontWeight::Regular, sub_pt);
                if let Some(first_sub) = sub_lines.first() {
                    let _ = write!(
                        svg,
                        r#"<text x="{:.2}" y="{:.2}" font-family="Inter" font-weight="400" font-size="{:.2}" fill="{}">{}</text>"#,
                        lx,
                        ly + sub_pt * 0.90,
                        sub_pt,
                        theme.ink_muted,
                        xml_escape(first_sub)
                    );
                    ly += sub_pt * 1.20;
                }
            }
            main_edit_hotspots.push(PosterEditHotspot {
                kind: "store_info".to_string(),
                x_pt: lx - 4.0,
                y_pt: title_block_top - 3.0,
                width_pt: left_text_max_w + 8.0,
                height_pt: (ly - title_block_top).max(title_pt) + 6.0,
            });

            let score_x = hx + hdr_w - qr_reserved_w - score_block_w;
            let score_box_h = (hdr_h - 24.0).clamp(54.0, 116.0);
            let score_y = hy + (hdr_h - score_box_h) * 0.5;
            let _ = write!(
                svg,
                r#"<rect x="{:.2}" y="{:.2}" width="{:.2}" height="{:.2}" rx="10" fill="{}"/>"#,
                score_x, score_y, score_block_w, score_box_h, theme.accent_soft
            );
            let num_y = score_y + score_box_h * 0.5 + score_num_pt * 0.28;
            let _ = write!(
                svg,
                r#"<text x="{:.2}" y="{:.2}" font-family="Inter" font-weight="700" font-size="{:.2}" fill="{}">{:.1}</text>"#,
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
                r#"<text x="{:.2}" y="{:.2}" font-family="Inter" font-weight="600" font-size="{:.2}" fill="{}">{}</text>"#,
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
            Some((profile, platform, h_scale, layout.show_qr_on_main))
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
            );
            emb_h = h;
            main_edit_hotspots.extend(sbc_hotspots);
            let empty_x = cards_x + store_card_w + 14.0;
            let empty_w = (cards_w - store_card_w - 14.0).max(120.0);
            let _ = write!(
                svg,
                r#"<rect x="{:.2}" y="{:.2}" width="{:.2}" height="{:.2}" rx="12" fill="{}" stroke="{}" stroke-dasharray="6 4"/><text x="{:.2}" y="{:.2}" text-anchor="middle" font-family="Inter" font-weight="600" font-size="12" fill="{}">Select or drag reviews on the left.</text>"#,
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
                r#"<rect x="{:.2}" y="{:.2}" width="{:.2}" height="{:.2}" rx="12" fill="{}" stroke="{}" stroke-dasharray="6 4"/><text x="{:.2}" y="{:.2}" text-anchor="middle" font-family="Inter" font-weight="600" font-size="13" fill="{}">Select or drag reviews from the left to place them on this poster.</text>"#,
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
        r#"<text x="{:.2}" y="{:.2}" text-anchor="middle" font-family="Inter" font-weight="400" font-size="8.5" fill="{}">{}</text>"#,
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

    let (standalone_qr_svg, qr_card_edit_hotspots) =
        render_standalone_qr_card_with_hotspots(profile)?;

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
    Ok(render_standalone_qr_card_with_hotspots(profile)?.0)
}

fn render_standalone_qr_card_with_hotspots(
    profile: &StoreProfile,
) -> Result<(String, Vec<PosterEditHotspot>), String> {
    let platform = Platform::from_str_lossy(&profile.platform)?;
    let theme = theme_for(platform);
    let locale = profile.poster_locale.as_str();
    let strings = get_poster_strings(locale);

    let w = 297.64f32; // A6 width (105 mm)
    let h = 419.53f32; // A6 height (148 mm)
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
    let _ = write!(
        svg,
        r#"<rect x="16" y="16" width="{:.2}" height="{:.2}" rx="16" fill="{}" stroke="{}" stroke-width="1.5"/>"#,
        w - 32.0,
        h - 32.0,
        theme.card_bg,
        theme.header_border
    );
    let _ = write!(
        svg,
        r#"<rect x="34" y="28" width="{:.2}" height="6" rx="3" fill="{}"/>"#,
        w - 68.0,
        theme.accent
    );

    // Centered platform badge
    let pill_label = platform.display_name();
    let pill_text_w = measure_text_width_pt(pill_label, FontWeight::Bold, 10.5);
    let pill_w = pill_text_w + 30.0;
    let _ = render_platform_pill_svg(&mut svg, &theme, (w - pill_w) * 0.5, 46.0, 10.5);

    // Store Name
    let title_y_start = 78.0f32;
    let mut cy = title_y_start;
    let name_lines = wrap_text_lines(&profile.store_name, w - 64.0, FontWeight::Bold, 16.5);
    for nl in name_lines.iter().take(2) {
        let _ = write!(
            svg,
            r#"<text x="{:.2}" y="{:.2}" text-anchor="middle" font-family="Inter" font-weight="700" font-size="16.5" fill="{}">{}</text>"#,
            w * 0.5,
            cy + 14.0,
            theme.ink,
            xml_escape(nl)
        );
        cy += 20.0;
    }
    hotspots.push(PosterEditHotspot {
        kind: "store_info".to_string(),
        x_pt: 28.0,
        y_pt: title_y_start - 4.0,
        width_pt: w - 56.0,
        height_pt: (cy - title_y_start).max(20.0) + 8.0,
    });

    // Current Overall Score badge
    cy += 6.0;
    let icon_sz = 14.0f32;
    let icons_total_w = 5.0 * icon_sz + 4.0 * (icon_sz * 0.22);
    let row_w = 34.0 + icons_total_w;
    let rx_start = (w - row_w) * 0.5;
    let _ = write!(
        svg,
        r#"<text x="{:.2}" y="{:.2}" font-family="Inter" font-weight="700" font-size="15.0" fill="{}">{:.1}</text>"#,
        rx_start,
        cy + 12.5,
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
    cy += 26.0;

    // Large Vector QR Code
    let qr_sz = 176.0f32;
    let qx = (w - qr_sz) * 0.5;
    let qr_y = cy;
    render_vector_qr_svg(&mut svg, &profile.review_qr_url, qx, qr_y, qr_sz, theme.ink);
    hotspots.push(PosterEditHotspot {
        kind: "qr_url".to_string(),
        x_pt: qx - 4.0,
        y_pt: qr_y - 4.0,
        width_pt: qr_sz + 8.0,
        height_pt: qr_sz + 8.0,
    });
    cy += qr_sz + 26.0;

    // Call to Action
    let _ = write!(
        svg,
        r#"<text x="{:.2}" y="{:.2}" text-anchor="middle" font-family="Inter" font-weight="700" font-size="14.5" fill="{}">{}</text>"#,
        w * 0.5,
        cy,
        theme.accent,
        xml_escape(strings.scan_title)
    );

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
            overall_rating: 4.9,
            total_review_count: 120,
            review_qr_url: "https://g.page/r/example/review".to_string(),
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
}
