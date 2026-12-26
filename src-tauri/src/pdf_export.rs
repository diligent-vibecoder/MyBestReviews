use crate::poster_svg::{FONT_INTER_BOLD, FONT_INTER_REGULAR, FONT_INTER_SEMIBOLD};
use svg2pdf::{usvg, ConversionOptions, PageOptions};

/// Converts a self-contained MyBestReviews poster or QR card SVG into true vector PDF bytes
/// using embedded Inter TrueType fonts so typography and metrics are 100% consistent across OSes.
pub fn convert_svg_to_vector_pdf(svg_markup: &str) -> Result<Vec<u8>, String> {
    let mut options = usvg::Options {
        font_family: "Inter".to_string(),
        ..usvg::Options::default()
    };

    {
        let db = options.fontdb_mut();
        db.load_font_data(FONT_INTER_REGULAR.to_vec());
        db.load_font_data(FONT_INTER_SEMIBOLD.to_vec());
        db.load_font_data(FONT_INTER_BOLD.to_vec());
        db.set_sans_serif_family("Inter");
    }

    let tree = usvg::Tree::from_str(svg_markup, &options)
        .map_err(|e| format!("Failed to parse SVG for vector PDF conversion: {}", e))?;

    svg2pdf::to_pdf(&tree, ConversionOptions::default(), PageOptions::default())
        .map_err(|e| format!("Failed to generate vector PDF: {}", e))
}
