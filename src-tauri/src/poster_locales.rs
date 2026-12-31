use crate::models::Platform;
use chrono::{DateTime, Datelike, NaiveDate};

pub struct PosterStrings {
    pub code: &'static str,
    pub scan_title: &'static str,
    pub read_reviews_title: &'static str,
    pub missing_qr_line1: &'static str,
    pub missing_qr_line2: &'static str,
    pub translated_by_google: &'static str,
    pub owner_reply_label: &'static str,
    pub verified_badge: &'static str,
}

pub fn get_poster_strings(locale: &str) -> PosterStrings {
    match locale.trim().to_lowercase().as_str() {
        "it" => PosterStrings {
            code: "it",
            scan_title: "Lascia una recensione",
            read_reviews_title: "Leggi le recensioni",
            missing_qr_line1: "LINK QR",
            missing_qr_line2: "MANCANTE",
            translated_by_google: "Tradotto da Google",
            owner_reply_label: "Risposta del proprietario",
            verified_badge: "Recensioni integrali non modificate",
        },
        "fr" => PosterStrings {
            code: "fr",
            scan_title: "Donnez votre avis",
            read_reviews_title: "Lire nos avis",
            missing_qr_line1: "LIEN QR",
            missing_qr_line2: "MANQUANT",
            translated_by_google: "Traduit par Google",
            owner_reply_label: "Réponse du propriétaire",
            verified_badge: "Avis clients intégraux non modifiés",
        },
        "de" => PosterStrings {
            code: "de",
            scan_title: "Bewerten Sie uns",
            read_reviews_title: "Rezensionen lesen",
            missing_qr_line1: "QR-LINK",
            missing_qr_line2: "FEHLT",
            translated_by_google: "Übersetzt von Google",
            owner_reply_label: "Antwort vom Inhaber",
            verified_badge: "Unveränderte Original-Kundenrezensionen",
        },
        "es" => PosterStrings {
            code: "es",
            scan_title: "Déjanos tu reseña",
            read_reviews_title: "Lee nuestras reseñas",
            missing_qr_line1: "FALTA",
            missing_qr_line2: "ENLACE QR",
            translated_by_google: "Traducido por Google",
            owner_reply_label: "Respuesta del propietario",
            verified_badge: "Reseñas íntegras sin editar",
        },
        "pt" => PosterStrings {
            code: "pt",
            scan_title: "Deixe sua avaliação",
            read_reviews_title: "Leia nossas avaliações",
            missing_qr_line1: "FALTA",
            missing_qr_line2: "LINK QR",
            translated_by_google: "Traduzido pelo Google",
            owner_reply_label: "Resposta do proprietário",
            verified_badge: "Avaliações originais na íntegra",
        },
        "nl" => PosterStrings {
            code: "nl",
            scan_title: "Laat een review achter",
            read_reviews_title: "Lees onze reviews",
            missing_qr_line1: "QR-LINK",
            missing_qr_line2: "ONTBREEKT",
            translated_by_google: "Vertaald door Google",
            owner_reply_label: "Reactie van de eigenaar",
            verified_badge: "Onbewerkte originele klantreviews",
        },
        _ => PosterStrings {
            code: "en",
            scan_title: "Leave us a review",
            read_reviews_title: "Read our reviews",
            missing_qr_line1: "MISSING",
            missing_qr_line2: "QR LINK",
            translated_by_google: "Translated by Google",
            owner_reply_label: "Response from the owner",
            verified_badge: "Authentic unedited customer reviews",
        },
    }
}

pub fn format_based_on_reviews(count: i64, platform: Platform, locale: &str) -> String {
    let p_name = platform.display_name();
    match locale.trim().to_lowercase().as_str() {
        "it" => format!("Basato su {} recensioni su {}", count, p_name),
        "fr" => format!("Basé sur {} avis sur {}", count, p_name),
        "de" => format!("Basierend auf {} Rezensionen auf {}", count, p_name),
        "es" => format!("Basado en {} reseñas en {}", count, p_name),
        "pt" => format!("Com base em {} avaliações no {}", count, p_name),
        "nl" => format!("Gebaseerd op {} reviews op {}", count, p_name),
        _ => format!("Based on {} reviews on {}", count, p_name),
    }
}

pub fn format_captured_footer(captured_iso: &str, platform: Platform, locale: &str) -> String {
    let date_str = format_calendar_date(captured_iso, "", locale);
    let strings = get_poster_strings(locale);
    let p_name = platform.display_name();
    match strings.code {
        "it" => format!(
            "{} da {} · Rilevate il {}",
            strings.verified_badge, p_name, date_str
        ),
        "fr" => format!(
            "{} ({}) · Relevés le {}",
            strings.verified_badge, p_name, date_str
        ),
        "de" => format!(
            "{} von {} · Stand: {}",
            strings.verified_badge, p_name, date_str
        ),
        "es" => format!(
            "{} de {} · Capturadas el {}",
            strings.verified_badge, p_name, date_str
        ),
        "pt" => format!(
            "{} ({}) · Capturadas em {}",
            strings.verified_badge, p_name, date_str
        ),
        "nl" => format!(
            "{} van {} · Opgehaald op {}",
            strings.verified_badge, p_name, date_str
        ),
        _ => format!(
            "{} on {} · Captured on {}",
            strings.verified_badge, p_name, date_str
        ),
    }
}

fn month_abbrev(month: u32, locale: &str) -> &'static str {
    let idx = (month.clamp(1, 12) - 1) as usize;
    match locale.trim().to_lowercase().as_str() {
        "it" => ["gen", "feb", "mar", "apr", "mag", "giu", "lug", "ago", "set", "ott", "nov", "dic"][idx],
        "fr" => ["janv.", "févr.", "mars", "avr.", "mai", "juin", "juil.", "août", "sept.", "oct.", "nov.", "déc."][idx],
        "de" => ["Jan.", "Feb.", "März", "Apr.", "Mai", "Juni", "Juli", "Aug.", "Sept.", "Okt.", "Nov.", "Dez."][idx],
        "es" => ["ene", "feb", "mar", "abr", "may", "jun", "jul", "ago", "sep", "oct", "nov", "dic"][idx],
        "pt" => ["jan", "fev", "mar", "abr", "mai", "jun", "jul", "ago", "set", "out", "nov", "dez"][idx],
        "nl" => ["jan", "feb", "mrt", "apr", "mei", "jun", "jul", "aug", "sep", "okt", "nov", "dec"][idx],
        _ => ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"][idx],
    }
}

/// Formats an ISO-8601 date/time into a clean, permanent calendar date (`"17 Nov 2026"` or `"Nov 17, 2026"`)
/// so printed posters never become stale with `"2 weeks ago"`. Falls back to `raw_fallback` if non-ISO.
pub fn format_calendar_date(iso: &str, raw_fallback: &str, locale: &str) -> String {
    let trimmed = iso.trim();
    let ymd_opt: Option<(i32, u32, u32)> = if let Ok(dt) = DateTime::parse_from_rfc3339(trimmed) {
        Some((dt.year(), dt.month(), dt.day()))
    } else if let Some(prefix) = trimmed.get(0..10) {
        NaiveDate::parse_from_str(prefix, "%Y-%m-%d")
            .ok()
            .map(|nd| (nd.year(), nd.month(), nd.day()))
    } else {
        None
    };

    if let Some((year, month, day)) = ymd_opt {
        let m_str = month_abbrev(month, locale);
        return match locale.trim().to_lowercase().as_str() {
            "en" => format!("{} {}, {}", m_str, day, year),
            "de" => format!("{}. {} {}", day, m_str, year),
            _ => format!("{} {} {}", day, m_str, year),
        };
    }

    if !raw_fallback.trim().is_empty() {
        raw_fallback.trim().to_string()
    } else {
        trimmed.to_string()
    }
}
