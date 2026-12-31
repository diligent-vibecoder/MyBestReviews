use whatlang::{detect, Lang};

const TRANSLATED_MARKERS: &[&str] = &[
    "(Translated by Google)",
    "(Tradotto da Google)",
    "(Traduit par Google)",
    "(Übersetzt von Google)",
    "(Traducido por Google)",
    "(Traduzido pelo Google)",
    "(Vertaald door Google)",
];

const ORIGINAL_MARKERS: &[&str] = &[
    "(Original)",
    "(Originale)",
    "(Texto original)",
    "(Originaltext)",
    "(Texte d'origine)",
    "(Origineel)",
];

/// Splits a raw Google review comment into `(pure_original_text, optional_google_translation)`.
/// Never alters or edits the customer's words; strictly separates Google's appended/prepended
/// auto-translation block when present.
pub fn split_google_translation(raw: &str) -> (String, Option<String>) {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return (String::new(), None);
    }

    // Case 1: Starts with "(Translated by Google) ... \n\n(Original)\n..."
    for t_marker in TRANSLATED_MARKERS {
        if let Some(after_t) = strip_prefix_case_insensitive(trimmed, t_marker) {
            for o_marker in ORIGINAL_MARKERS {
                if let Some((trans_part, orig_part)) = split_once_case_insensitive(after_t, o_marker) {
                    let orig_clean = orig_part.trim().to_string();
                    let trans_clean = trans_part.trim().to_string();
                    if !orig_clean.is_empty() {
                        return (
                            orig_clean,
                            if trans_clean.is_empty() {
                                None
                            } else {
                                Some(trans_clean)
                            },
                        );
                    }
                }
            }
        }
    }

    // Case 2: "<Original text>\n\n(Translated by Google)\n<Translated text>"
    for t_marker in TRANSLATED_MARKERS {
        if let Some((orig_part, trans_part)) = split_once_case_insensitive(trimmed, t_marker) {
            let orig_clean = orig_part.trim().to_string();
            let trans_clean = trans_part.trim().to_string();
            if !orig_clean.is_empty() {
                return (
                    orig_clean,
                    if trans_clean.is_empty() {
                        None
                    } else {
                        Some(trans_clean)
                    },
                );
            }
        }
    }

    (trimmed.to_string(), None)
}

fn strip_prefix_case_insensitive<'a>(haystack: &'a str, needle: &str) -> Option<&'a str> {
    if haystack.len() < needle.len() {
        return None;
    }
    if haystack.is_char_boundary(needle.len())
        && haystack[..needle.len()].eq_ignore_ascii_case(needle)
    {
        return Some(&haystack[needle.len()..]);
    }
    let lower_h = haystack.to_lowercase();
    let lower_n = needle.to_lowercase();
    if lower_h.starts_with(&lower_n) {
        // Walk char count to slice clean UTF-8 boundary on original haystack
        let n_chars = needle.chars().count();
        let byte_idx = haystack
            .char_indices()
            .nth(n_chars)
            .map(|(i, _)| i)
            .unwrap_or(haystack.len());
        return Some(&haystack[byte_idx..]);
    }
    None
}

fn split_once_case_insensitive<'a>(haystack: &'a str, needle: &str) -> Option<(&'a str, &'a str)> {
    let lower_h = haystack.to_lowercase();
    let lower_n = needle.to_lowercase();
    let lower_pos = lower_h.find(&lower_n)?;
    let prefix_chars = lower_h[..lower_pos].chars().count();
    let needle_chars = needle.chars().count();

    let start_byte = haystack
        .char_indices()
        .nth(prefix_chars)
        .map(|(i, _)| i)
        .unwrap_or(0);
    let end_byte = haystack
        .char_indices()
        .nth(prefix_chars + needle_chars)
        .map(|(i, _)| i)
        .unwrap_or(haystack.len());

    Some((&haystack[..start_byte], &haystack[end_byte..]))
}

pub fn normalize_lang_hint(hint: &str) -> Option<String> {
    let clean = hint.trim().to_lowercase();
    if clean.is_empty() {
        return None;
    }
    let primary = clean.split(['-', '_']).next().unwrap_or("").trim();
    match primary {
        "en" | "eng" => Some("en".to_string()),
        "it" | "ita" => Some("it".to_string()),
        "fr" | "fra" | "fre" => Some("fr".to_string()),
        "de" | "deu" | "ger" => Some("de".to_string()),
        "es" | "spa" => Some("es".to_string()),
        "pt" | "por" => Some("pt".to_string()),
        "nl" | "nld" | "dut" => Some("nl".to_string()),
        "pl" | "pol" => Some("pl".to_string()),
        "el" | "ell" | "gre" => Some("el".to_string()),
        "ja" | "jpn" => Some("ja".to_string()),
        "zh" | "cmn" | "zho" => Some("zh".to_string()),
        "ko" | "kor" => Some("ko".to_string()),
        "ru" | "rus" => Some("ru".to_string()),
        "ar" | "ara" => Some("ar".to_string()),
        "sv" | "swe" => Some("sv".to_string()),
        "da" | "dan" => Some("da".to_string()),
        "fi" | "fin" => Some("fi".to_string()),
        "no" | "nob" | "nno" | "nor" | "nb" | "nn" => Some("no".to_string()),
        "cs" | "ces" | "cze" => Some("cs".to_string()),
        "hu" | "hun" => Some("hu".to_string()),
        "ro" | "ron" | "rum" => Some("ro".to_string()),
        "tr" | "tur" => Some("tr".to_string()),
        "uk" | "ukr" => Some("uk".to_string()),
        "he" | "heb" | "iw" => Some("he".to_string()),
        "bg" | "bul" => Some("bg".to_string()),
        "hr" | "hrv" => Some("hr".to_string()),
        "sr" | "srp" => Some("sr".to_string()),
        "sk" | "slk" | "slo" => Some("sk".to_string()),
        "sl" | "slv" => Some("sl".to_string()),
        "lt" | "lit" => Some("lt".to_string()),
        "lv" | "lav" => Some("lv".to_string()),
        "et" | "est" => Some("et".to_string()),
        "ca" | "cat" => Some("ca".to_string()),
        "vi" | "vie" => Some("vi".to_string()),
        "th" | "tha" => Some("th".to_string()),
        "id" | "ind" | "in" => Some("id".to_string()),
        "hi" | "hin" => Some("hi".to_string()),
        "fa" | "pes" | "per" | "fas" => Some("fa".to_string()),
        "und" => Some("und".to_string()),
        s if s.len() == 2 && s.chars().all(|c| c.is_ascii_alphabetic()) => Some(s.to_string()),
        _ => None,
    }
}

fn is_cjk_script_char(c: char) -> bool {
    matches!(
        c as u32,
        0x3040..=0x30FF // Hiragana & Katakana
        | 0x3400..=0x4DBF // CJK Extension A
        | 0x4E00..=0x9FFF // CJK Unified Ideographs
        | 0xAC00..=0xD7AF // Hangul Syllables
    )
}

/// Returns `true` when a review has fewer than 5 words (accounting for unspaced CJK scripts).
/// Reviews with `< 5` words are placed in the `"und"` (`"Short"`) category.
pub fn is_short_review_text(original_text: &str) -> bool {
    let trimmed = original_text.trim();
    if trimmed.is_empty() {
        return true;
    }
    let cjk_count = trimmed.chars().filter(|&c| is_cjk_script_char(c)).count();
    if cjk_count >= 8 {
        return false;
    }
    let word_count = trimmed
        .split_whitespace()
        .filter(|w| w.chars().any(|c| c.is_alphanumeric()))
        .count();
    word_count < 5
}

/// Offline, zero-API-cost language detection on the pure original customer review text.
/// Reviews with fewer than 5 words always go to `"und"` (`"Short"`).
/// For 5+ word reviews, combines platform hint (when reliable), short-review lexical/diacritic
/// scoring, and `whatlang` trigram/script detection.
pub fn detect_review_language(original_text: &str, platform_hint: Option<&str>) -> String {
    if is_short_review_text(original_text) {
        return "und".to_string();
    }

    if let Some(h) = platform_hint.and_then(normalize_lang_hint) {
        if h != "und" {
            return h;
        }
    }

    let trimmed = original_text.trim();
    let alpha_count = trimmed.chars().filter(|c| c.is_alphabetic()).count();
    if alpha_count == 0 {
        return "und".to_string();
    }

    // Tokenize words cleanly
    let tokens: Vec<String> = trimmed
        .to_lowercase()
        .split(|c: char| !c.is_alphabetic() && c != '\'' && c != '’')
        .filter(|w| !w.is_empty())
        .map(|w| w.trim_matches(|c| c == '\'' || c == '’').to_string())
        .filter(|w| !w.is_empty())
        .collect();

    if tokens.is_empty() {
        return "und".to_string();
    }

    // Short-text storefront lexical booster (excels on 5-12 word reviews where trigram models hesitate)
    let lex_winner = score_short_storefront_lexicon(&tokens, trimmed);
    if tokens.len() <= 10 {
        if let Some((lang, score)) = &lex_winner {
            if *score >= 2 {
                return lang.clone();
            }
        }
    }

    if let Some(info) = detect(trimmed) {
        let mapped = map_whatlang(info.lang());
        if info.is_reliable() || lex_winner.is_none() {
            if mapped != "und" {
                return mapped.to_string();
            }
        }
        if let Some((lex_lang, lex_score)) = &lex_winner {
            if *lex_score >= 2 {
                return lex_lang.clone();
            }
        }
        if mapped != "und" {
            return mapped.to_string();
        }
    }

    if let Some((lex_lang, _)) = lex_winner {
        return lex_lang;
    }

    "und".to_string()
}

fn score_short_storefront_lexicon(tokens: &[String], raw: &str) -> Option<(String, i32)> {
    const EN_WORDS: &[&str] = &[
        "the", "and", "with", "very", "great", "good", "best", "friendly", "staff", "service",
        "coffee", "food", "delicious", "place", "lovely", "fresh", "amazing", "recommend", "back",
        "our", "were", "was", "had", "here", "nice", "shop", "warm",
    ];
    const IT_WORDS: &[&str] = &[
        "il", "lo", "la", "gli", "le", "un", "una", "con", "per", "molto", "ottimo", "ottima",
        "buono", "buona", "buonissimo", "caffè", "gelato", "personale", "gentile", "gentilissimo",
        "cortese", "locale", "sempre", "fresco", "freschi", "qualità", "consigliato", "torneremo",
        "grazie", "anche", "tutto", "pasta", "dolci", "colazione", "artigianale",
    ];
    const FR_WORDS: &[&str] = &[
        "le", "la", "les", "des", "une", "très", "tres", "bon", "bonne", "accueil", "chaleureux",
        "délicieux", "delicieux", "merci", "service", "superbe", "parfait", "glaces", "café",
        "maison", "prix", "petit", "avec", "nous", "dans", "pour", "recommande", "beaucoup",
    ];
    const DE_WORDS: &[&str] = &[
        "der", "die", "das", "und", "mit", "sehr", "lecker", "freundlich", "freundliche",
        "bedienung", "personal", "kaffee", "eis", "immer", "wieder", "toller", "kleiner", "laden",
        "frisch", "alles", "gute", "preis", "empfehlen", "hausgemacht", "super",
    ];
    const ES_WORDS: &[&str] = &[
        "el", "la", "los", "las", "una", "con", "muy", "bueno", "buena", "rico", "riquísimo",
        "delicioso", "atención", "atencion", "trato", "excelente", "todo", "lugar", "personal",
        "amable", "gracias", "volveremos", "mejor", "café", "comida", "para",
    ];
    const PT_WORDS: &[&str] = &[
        "muito", "bom", "boa", "ótimo", "otimo", "atendimento", "simpático", "delicioso", "café",
        "sempre", "obrigado", "recomendo", "espaço", "qualidade", "tudo", "com", "para",
    ];
    const NL_WORDS: &[&str] = &[
        "het", "een", "zeer", "heel", "lekker", "vriendelijk", "personeel", "koffie", "goed",
        "goede", "altijd", "aanrader", "gezellig", "heerlijk", "bediening",
    ];

    let mut scores = [
        ("en", 0i32),
        ("it", 0i32),
        ("fr", 0i32),
        ("de", 0i32),
        ("es", 0i32),
        ("pt", 0i32),
        ("nl", 0i32),
    ];

    let lower = raw.to_lowercase();
    if lower.contains('ß') || lower.contains('ä') || lower.contains('ö') || lower.contains('ü') {
        scores[3].1 += 2; // de
    }
    if lower.contains('¿') || lower.contains('¡') || lower.contains('ñ') {
        scores[4].1 += 3; // es
    }
    if lower.contains('ã') || lower.contains('õ') {
        scores[5].1 += 3; // pt
    }
    if lower.contains("œ") || lower.contains('ç') || lower.contains("c'est") || lower.contains("d'un") {
        scores[2].1 += 2; // fr
    }

    for tok in tokens {
        let w = tok.as_str();
        if EN_WORDS.contains(&w) {
            scores[0].1 += 1;
        }
        if IT_WORDS.contains(&w) {
            scores[1].1 += 1;
        }
        if FR_WORDS.contains(&w) {
            scores[2].1 += 1;
        }
        if DE_WORDS.contains(&w) {
            scores[3].1 += 1;
        }
        if ES_WORDS.contains(&w) {
            scores[4].1 += 1;
        }
        if PT_WORDS.contains(&w) {
            scores[5].1 += 1;
        }
        if NL_WORDS.contains(&w) {
            scores[6].1 += 1;
        }
    }

    scores.sort_by(|a, b| b.1.cmp(&a.1));
    if scores[0].1 > 0 && scores[0].1 > scores[1].1 {
        Some((scores[0].0.to_string(), scores[0].1))
    } else {
        None
    }
}

fn map_whatlang(lang: Lang) -> &'static str {
    match lang {
        Lang::Eng => "en",
        Lang::Ita => "it",
        Lang::Fra => "fr",
        Lang::Deu => "de",
        Lang::Spa => "es",
        Lang::Por => "pt",
        Lang::Nld => "nl",
        Lang::Pol => "pl",
        Lang::Ell => "el",
        Lang::Jpn => "ja",
        Lang::Cmn => "zh",
        Lang::Kor => "ko",
        Lang::Rus => "ru",
        Lang::Ara => "ar",
        Lang::Swe => "sv",
        Lang::Dan => "da",
        Lang::Fin => "fi",
        Lang::Nob => "no",
        Lang::Ces => "cs",
        Lang::Hun => "hu",
        Lang::Ron => "ro",
        Lang::Tur => "tr",
        Lang::Ukr => "uk",
        Lang::Heb => "he",
        Lang::Bul => "bg",
        Lang::Bel => "be",
        Lang::Slv => "sl",
        Lang::Hrv => "hr",
        Lang::Srp => "sr",
        Lang::Mkd => "mk",
        Lang::Lit => "lt",
        Lang::Lav => "lv",
        Lang::Est => "et",
        Lang::Slk => "sk",
        Lang::Cat => "ca",
        Lang::Vie => "vi",
        Lang::Tha => "th",
        Lang::Ind => "id",
        Lang::Hin => "hi",
        Lang::Ben => "bn",
        Lang::Urd => "ur",
        Lang::Pes => "fa",
        Lang::Kat => "ka",
        Lang::Hye => "hy",
        Lang::Aze => "az",
        Lang::Uzb => "uz",
        Lang::Afr => "af",
        Lang::Tgl => "tl",
        Lang::Tam => "ta",
        Lang::Tel => "te",
        Lang::Mar => "mr",
        Lang::Guj => "gu",
        Lang::Kan => "kn",
        Lang::Mal => "ml",
        Lang::Pan => "pa",
        Lang::Ori => "or",
        Lang::Mya => "my",
        Lang::Nep => "ne",
        Lang::Sin => "si",
        Lang::Khm => "km",
        Lang::Amh => "am",
        Lang::Yid => "yi",
        Lang::Epo => "eo",
        Lang::Lat => "la",
        Lang::Jav => "jv",
        Lang::Tuk => "tk",
        Lang::Aka => "ak",
        Lang::Zul => "zu",
        Lang::Sna => "sn",
    }
}

pub fn language_display_name(code: &str) -> &'static str {
    match code.trim().to_lowercase().as_str() {
        "en" => "English",
        "it" => "Italiano",
        "fr" => "Français",
        "de" => "Deutsch",
        "es" => "Español",
        "pt" => "Português",
        "nl" => "Nederlands",
        "pl" => "Polski",
        "el" => "Ελληνικά",
        "ja" => "日本語",
        "zh" => "中文",
        "ko" => "한국어",
        "ru" => "Русский",
        "ar" => "العربية",
        "sv" => "Svenska",
        "da" => "Dansk",
        "fi" => "Suomi",
        "no" | "nb" | "nn" => "Norsk",
        "cs" => "Čeština",
        "hu" => "Magyar",
        "ro" => "Română",
        "tr" => "Türkçe",
        "uk" => "Українська",
        "he" | "iw" => "עברית",
        "bg" => "Български",
        "be" => "Беларуская",
        "sl" => "Slovenščina",
        "hr" => "Hrvatski",
        "sr" => "Српски",
        "mk" => "Македонски",
        "lt" => "Lietuvių",
        "lv" => "Latviešu",
        "et" => "Eesti",
        "sk" => "Slovenčina",
        "ca" => "Català",
        "eu" => "Euskara",
        "gl" => "Galego",
        "sq" => "Shqip",
        "bs" => "Bosanski",
        "is" => "Íslenska",
        "ga" => "Gaeilge",
        "cy" => "Cymraeg",
        "mt" => "Malti",
        "vi" => "Tiếng Việt",
        "th" => "ไทย",
        "id" | "in" => "Indonesia",
        "ms" => "Melayu",
        "tl" | "fil" => "Tagalog",
        "hi" => "हिन्दी",
        "bn" => "বাংলা",
        "ur" => "اردو",
        "fa" => "فارسی",
        "ka" => "ქართული",
        "hy" => "Հայերեն",
        "az" => "Azərbaycanca",
        "uz" => "Oʻzbekcha",
        "kk" => "Қазақша",
        "af" => "Afrikaans",
        "sw" => "Kiswahili",
        "am" => "አማርኛ",
        "ta" => "தமிழ்",
        "te" => "తెలుగు",
        "mr" => "मराठी",
        "gu" => "ગુજરાતી",
        "kn" => "ಕನ್ನಡ",
        "ml" => "മലയാളം",
        "pa" => "ਪੰਜਾਬੀ",
        "or" => "ଓଡ଼ିଆ",
        "my" => "မြန်မာ",
        "ne" => "नेपाली",
        "si" => "සිංහල",
        "km" => "ខ្មែរ",
        "yi" => "ייִדיש",
        "eo" => "Esperanto",
        "la" => "Latina",
        "jv" => "Jawa",
        "tk" => "Türkmençe",
        "ak" => "Akan",
        "zu" => "isiZulu",
        "sn" => "chiShona",
        "und" => "Short",
        _ => "Other",
    }
}
