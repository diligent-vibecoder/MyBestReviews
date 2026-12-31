use crate::poster_svg::{FONT_INTER_BOLD, FONT_INTER_REGULAR, FONT_INTER_SEMIBOLD};
use std::sync::{Arc, OnceLock};
use svg2pdf::{usvg, ConversionOptions, PageOptions};

static SHARED_FONT_DB: OnceLock<Arc<usvg::fontdb::Database>> = OnceLock::new();

fn shared_fontdb() -> Arc<usvg::fontdb::Database> {
    SHARED_FONT_DB
        .get_or_init(|| {
            let mut db = usvg::fontdb::Database::new();
            // Load system fonts first so bundled Inter takes priority for Latin/European glyphs
            // while system CJK/Arabic/Hebrew/Thai fonts seamlessly render non-Latin glyphs!
            db.load_system_fonts();
            db.load_font_data(FONT_INTER_REGULAR.to_vec());
            db.load_font_data(FONT_INTER_SEMIBOLD.to_vec());
            db.load_font_data(FONT_INTER_BOLD.to_vec());
            db.set_sans_serif_family("Inter");
            Arc::new(db)
        })
        .clone()
}

/// Converts a self-contained MyBestReviews poster or QR card SVG into true vector PDF bytes
/// using embedded Inter TrueType fonts plus system CJK/international fallback fonts.
pub fn convert_svg_to_vector_pdf(svg_markup: &str) -> Result<Vec<u8>, String> {
    let options = usvg::Options {
        font_family: "Inter".to_string(),
        fontdb: shared_fontdb(),
        ..usvg::Options::default()
    };

    let tree = usvg::Tree::from_str(svg_markup, &options)
        .map_err(|e| format!("Failed to parse SVG for vector PDF conversion: {}", e))?;

    svg2pdf::to_pdf(&tree, ConversionOptions::default(), PageOptions::default())
        .map_err(|e| format!("Failed to generate vector PDF: {}", e))
}
