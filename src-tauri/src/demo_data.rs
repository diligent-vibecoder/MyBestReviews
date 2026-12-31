use crate::models::{NewReviewInput, Platform};

pub struct DemoReviewSeed {
    pub input: NewReviewInput,
    pub clarity: f64,
    pub specificity: f64,
    pub warmth: f64,
}

pub fn default_demo_store_info(
    platform: Platform,
) -> (
    &'static str,
    &'static str,
    f64,
    i64,
    &'static str,
    &'static str,
) {
    match platform {
        Platform::GoogleMaps => (
            "Bottega del Caffè & Gelato",
            "Artisan Espresso · Gelateria · Pasticceria",
            4.7,
            184,
            "https://g.page/r/BottegaCaffeGelatoDemo/review",
            "https://maps.google.com/?q=Bottega+del+Caffe+Gelato+Demo",
        ),
        Platform::Tripadvisor => (
            "Osteria & Gelateria Belvedere",
            "Artisan Espresso · Gelateria · Pasticceria",
            4.7,
            246,
            "https://www.tripadvisor.com/UserReviewEdit-d000000-Osteria_Belvedere_Demo.html",
            "https://www.tripadvisor.com/Restaurant_Review-g000000-d000000-Reviews-Osteria_Belvedere_Demo.html",
        ),
    }
}

/// Returns true if `raw` is one of the built-in sample/demo QR links or legacy dummy URLs.
pub fn is_demo_qr_url(raw: &str) -> bool {
    let lower = raw.trim().to_ascii_lowercase();
    if lower.is_empty() {
        return false;
    }
    lower.contains("bottegacaffegelatodemo")
        || lower.contains("bottega+del+caffe+gelato+demo")
        || lower.contains("osteria_belvedere_demo")
        || lower.contains("mybestreviews.local")
}

#[allow(clippy::too_many_arguments)]
fn seed(
    prefix: &str,
    slug: &str,
    author_name: &str,
    rating: f64,
    original_text: &str,
    translated_text: Option<&str>,
    owner_reply_text: Option<&str>,
    owner_reply_at: Option<&str>,
    published_at: &str,
    raw_time_label: &str,
    detected_lang: &str,
    clarity: f64,
    specificity: f64,
    warmth: f64,
) -> DemoReviewSeed {
    DemoReviewSeed {
        input: NewReviewInput {
            external_uid: format!("{}_{}", prefix, slug),
            author_name: author_name.to_string(),
            rating,
            original_text: original_text.to_string(),
            translated_text: translated_text.map(|s| s.to_string()),
            owner_reply_text: owner_reply_text.map(|s| s.to_string()),
            owner_reply_at: owner_reply_at.map(|s| s.to_string()),
            published_at: published_at.to_string(),
            raw_time_label: raw_time_label.to_string(),
            detected_lang: detected_lang.to_string(),
        },
        clarity,
        specificity,
        warmth,
    }
}

/// Shared multilingual demo dataset (12 reviews × 3 languages = 36 reviews per platform).
/// Each language set (English, Italian, French) contains 9 positive reviews and 3 negative/bad reviews (1–2★).
pub fn build_demo_reviews(platform: Platform) -> Vec<DemoReviewSeed> {
    let p = match platform {
        Platform::GoogleMaps => "gdemo",
        Platform::Tripadvisor => "tademo",
    };

    vec![
        // =====================================================================
        // ENGLISH (12 reviews: 9 good, 3 bad)
        // =====================================================================
        seed(
            p, "en_01", "Elena Vance", 5.0,
            "Hands down the best pistachio gelato and morning cappuccino we had during our entire week in town. The owners greet everyone like old friends, and you can watch them roast small batches in the back!",
            None,
            Some("Thank you so much Elena! Come back anytime for a fresh warm brioche!"),
            Some("2026-11-18T10:15:00Z"),
            "2026-11-17T16:40:00Z", "Nov 17, 2026", "en",
            0.97, 0.95, 0.96,
        ),
        seed(
            p, "en_02", "Marcus Lindholm", 5.0,
            "Stopped in by chance on a rainy Tuesday and stayed for two espressos and an almond cornetto. Crisp flaky pastry, velvety crema on the espresso, and genuinely fair local prices.",
            None, None, None,
            "2026-10-29T09:12:00Z", "Oct 29, 2026", "en",
            0.95, 0.93, 0.91,
        ),
        seed(
            p, "en_03", "Hannah & Tom Becker", 5.0,
            "Small family-run gem right off the main square. Their dark chocolate sorbetto is dairy-free yet unbelievably rich, and the lemon granita tastes like fresh Amalfi lemons.",
            None, None, None,
            "2026-09-21T14:50:00Z", "Sep 21, 2026", "en",
            0.94, 0.96, 0.92,
        ),
        seed(
            p, "en_04", "David Chen", 5.0,
            "Zero tourist-trap gimmicks—just natural ingredients in lidded steel pozzetti tubs, spotless counter, and fast friendly service even when a line forms outside.",
            None, None, None,
            "2026-12-03T18:05:00Z", "Dec 3, 2026", "en",
            0.93, 0.92, 0.89,
        ),
        seed(
            p, "en_05", "Sarah O'Connor", 5.0,
            "We tried four gelaterias in the neighborhood and kept coming back here every evening. The roasted hazelnut with stracciatella is unforgettable.",
            None, None, None,
            "2026-08-14T20:30:00Z", "Aug 14, 2026", "en",
            0.92, 0.88, 0.93,
        ),
        seed(
            p, "en_06", "Claire & Julian Wright", 5.0,
            "Our favorite morning ritual of the whole trip! Warm ricotta cannoli filled to order right in front of us, paired with a smooth double macchiato and genuine smiles.",
            None,
            Some("So glad you enjoyed the freshly filled cannoli, Claire and Julian!"),
            Some("2026-11-23T09:30:00Z"),
            "2026-11-22T10:20:00Z", "Nov 22, 2026", "en",
            0.96, 0.94, 0.95,
        ),
        seed(
            p, "en_07", "Oliver Grant", 5.0,
            "Unbeatable affogato al caffè—hot single-origin espresso poured over silky fior di latte gelato. Simple, authentic, and worth walking twenty minutes out of your way.",
            None, None, None,
            "2026-12-08T15:40:00Z", "Dec 8, 2026", "en",
            0.95, 0.91, 0.92,
        ),
        seed(
            p, "en_08", "Jake P.", 5.0,
            "Good coffee, nice place.",
            None, None, None,
            "2026-11-02T11:00:00Z", "Nov 2, 2026", "en",
            0.62, 0.18, 0.45,
        ),
        seed(
            p, "en_09", "Rachel Meyers", 4.0,
            "Lovely pastries and super creamy fig gelato. Seating is limited to three small sidewalk tables, so it is best as a quick counter espresso or takeaway cone.",
            None, None, None,
            "2026-09-11T16:15:00Z", "Sep 11, 2026", "en",
            0.88, 0.84, 0.78,
        ),
        // English bad reviews (3)
        seed(
            p, "en_10", "Greg Morales", 2.0,
            "Waited almost twenty minutes on a Sunday afternoon only to be told they were out of pistachio and hazelnut. The vanilla cone I settled for was already melting when handed over.",
            None,
            Some("We are sorry about the Sunday rush, Greg—we make small fresh batches and sometimes sell out late in the afternoon."),
            Some("2026-10-19T11:00:00Z"),
            "2026-10-18T17:45:00Z", "Oct 18, 2026", "en",
            0.68, 0.62, 0.12,
        ),
        seed(
            p, "en_11", "Brenda K.", 1.0,
            "Terrible experience. My latte was lukewarm, the croissant tasted stale like it was baked yesterday, and the cashier seemed annoyed when I asked for a napkin.",
            None, None, None,
            "2026-11-11T09:50:00Z", "Nov 11, 2026", "en",
            0.55, 0.58, 0.05,
        ),
        seed(
            p, "en_12", "Kevin S.", 2.0,
            "Way too cramped inside and overpriced for tiny scoops. Nothing special compared to cheaper spots two blocks away.",
            None, None, None,
            "2026-08-27T14:20:00Z", "Aug 27, 2026", "en",
            0.52, 0.40, 0.10,
        ),

        // =====================================================================
        // ITALIAN (12 reviews: 9 good, 3 bad)
        // =====================================================================
        seed(
            p, "it_01", "Giulia Ferretti", 5.0,
            "Una vera bottega artigianale come una volta! Il gelato al pistacchio salato e la crema della nonna sono spaziali, e il caffè espresso ha un aroma intenso senza mai essere bruciato.",
            Some("A true artisan shop like in the old days! The salted pistachio gelato and grandma's cream are out of this world, and the espresso has an intense aroma without ever being burnt."),
            Some("Grazie di cuore Giulia, a presto!"),
            Some("2026-11-26T08:00:00Z"),
            "2026-11-25T17:22:00Z", "25 nov 2026", "it",
            0.96, 0.95, 0.95,
        ),
        seed(
            p, "it_02", "Lorenzo Cattaneo", 5.0,
            "Colazione perfetta ogni mattina: brioche sfogliate calde farcite al momento con crema al cioccolato fondente e personale sempre sorridente e velocissimo.",
            Some("Perfect breakfast every morning: warm flaky brioches filled to order with dark chocolate cream and always smiling, super fast staff."),
            None, None,
            "2026-12-10T08:45:00Z", "10 dic 2026", "it",
            0.95, 0.94, 0.92,
        ),
        seed(
            p, "it_03", "Martina Rinaldi", 5.0,
            "Materie prime eccellenti e zero coloranti artificiali. Anche i gusti alla frutta di stagione come fico e pesca sembrano appena colti dall'albero.",
            Some("Excellent raw ingredients and zero artificial coloring. Even the seasonal fruit flavors like fig and peach taste freshly picked from the tree."),
            None, None,
            "2026-09-05T16:10:00Z", "5 set 2026", "it",
            0.94, 0.91, 0.90,
        ),
        seed(
            p, "it_04", "Federico De Santis", 5.0,
            "Gelato nei pozzetti chiuso come deve essere, mantecato alla perfezione. La nocciola delle Langhe e il fondente 70% sono i migliori di tutta la città.",
            Some("Gelato kept in lidded steel pozzetti as it should be, churned to perfection. The Piedmont hazelnut and 70% dark chocolate are the best in the whole city."),
            None, None,
            "2026-12-01T19:45:00Z", "1 dic 2026", "it",
            0.95, 0.93, 0.94,
        ),
        seed(
            p, "it_05", "Chiara Lombardi", 5.0,
            "Cappuccino con schiuma setosa e torte fatte in casa che profumano di burro vero. Si sente la passione di chi lavora bene ogni singolo giorno.",
            None,
            Some("Grazie Chiara, ci fa immensamente piacere!"),
            Some("2026-10-16T09:10:00Z"),
            "2026-10-15T10:05:00Z", "15 ott 2026", "it",
            0.93, 0.89, 0.95,
        ),
        seed(
            p, "it_06", "Matteo Pellegrini", 5.0,
            "Granita al limone con brioche col tuppo da applausi! Locale curatissimo, pulizia impeccabile e proprietari di una gentilezza rara.",
            None, None, None,
            "2026-08-22T15:30:00Z", "22 ago 2026", "it",
            0.92, 0.90, 0.93,
        ),
        seed(
            p, "it_07", "Elena & Marco Conti", 5.0,
            "Tappa fissa del sabato pomeriggio con i bambini. Anche i gusti senza lattosio sono cremosissimi e la cialda del cono è sempre croccante.",
            None, None, None,
            "2026-11-08T17:00:00Z", "8 nov 2026", "it",
            0.94, 0.91, 0.92,
        ),
        seed(
            p, "it_08", "Simona V.", 5.0,
            "Ottimo caffè, bravi!",
            None, None, None,
            "2026-11-14T08:15:00Z", "14 nov 2026", "it",
            0.60, 0.16, 0.48,
        ),
        seed(
            p, "it_09", "Paolo B.", 4.0,
            "Caffè molto buono e dolci freschi, locale piccolino quindi nelle ore di punta bisogna aspettare qualche minuto fuori.",
            None, None, None,
            "2026-07-19T10:30:00Z", "19 lug 2026", "it",
            0.84, 0.78, 0.68,
        ),
        // Italian bad reviews (3)
        seed(
            p, "it_10", "Roberto Galli", 1.0,
            "Esperienza pessima. Ho ordinato un espresso macchiato e una brioche vuota, mi hanno portato un cappuccino freddo dopo dieci minuti e lo scontrino era pure sbagliato.",
            Some("Terrible experience. I ordered a macchiato and a plain brioche, they brought a cold cappuccino after ten minutes and even the receipt was wrong."),
            Some("Ci scusiamo sinceramente per l'errore Roberto, non è lo standard che vogliamo offrire."),
            Some("2026-10-05T12:00:00Z"),
            "2026-10-04T11:20:00Z", "4 ott 2026", "it",
            0.60, 0.61, 0.06,
        ),
        seed(
            p, "it_11", "Alessia M.", 2.0,
            "Prezzi troppo alti per una coppetta minuscola e gusti un po' troppo dolci per i miei gusti. Servizio frettoloso quando c'è coda.",
            None, None, None,
            "2026-09-14T18:10:00Z", "14 set 2026", "it",
            0.62, 0.50, 0.14,
        ),
        seed(
            p, "it_12", "Davide Ferri", 2.0,
            "Gelato già sciolto sul fondo della coppetta e tavolini esterni sporchi dalle consumazioni precedenti. Peccato, mi aspettavo molto meglio.",
            None, None, None,
            "2026-11-28T16:40:00Z", "28 nov 2026", "it",
            0.58, 0.54, 0.09,
        ),

        // =====================================================================
        // FRENCH (12 reviews: 9 good, 3 bad)
        // =====================================================================
        seed(
            p, "fr_01", "Camille Moreau", 5.0,
            "Un accueil adorable et des glaces artisanales d'une finesse incroyable ! Mention spéciale pour la noisette du Piémont et l'affogato préparé minute.",
            Some("Adorable welcome and artisanal gelato of incredible finesse! Special mention for the Piedmont hazelnut and the freshly made affogato."),
            Some("Merci infiniment Camille, au plaisir de vous revoir très vite !"),
            Some("2026-10-13T09:00:00Z"),
            "2026-10-12T15:18:00Z", "12 oct. 2026", "fr",
            0.96, 0.94, 0.96,
        ),
        seed(
            p, "fr_02", "Antoine Lefèvre", 5.0,
            "Une merveilleuse découverte : espresso torréfié sur place, cornetti encore tièdes à la crème pistache et sorbet chocolat noir intense. Rapport qualité-prix imbattable !",
            Some("A wonderful discovery: espresso roasted on site, still-warm pistachio cream cornetti, and intense dark chocolate sorbet. Unbeatable value for money!"),
            None, None,
            "2026-11-05T10:10:00Z", "5 nov. 2026", "fr",
            0.96, 0.95, 0.95,
        ),
        seed(
            p, "fr_03", "Sophie Marchand", 5.0,
            "Petite boutique familiale pleine de charme. Accueil chaleureux, conseils avisés sur les parfums de saison et pâtisseries sincères préparées avec de vrais ingrédients.",
            Some("Charming little family shop. Warm welcome, great advice on seasonal flavors, and honest pastries made with real ingredients."),
            None, None,
            "2026-10-02T16:25:00Z", "2 oct. 2026", "fr",
            0.94, 0.90, 0.93,
        ),
        seed(
            p, "fr_04", "Julien & Léa Bernard", 5.0,
            "Nous sommes revenus trois jours de suite ! La glace à la pistache grillée n'est pas trop sucrée et le cappuccino a une mousse d'une douceur remarquable.",
            None, None, None,
            "2026-12-06T11:30:00Z", "6 déc. 2026", "fr",
            0.95, 0.92, 0.94,
        ),
        seed(
            p, "fr_05", "Élodie Laurent", 5.0,
            "Enfin un vrai glacier artisanal sans colorants fluorescents ! Le granité au citron frais et le cornet maison croquant valent largement le détour.",
            None, None, None,
            "2026-09-18T14:55:00Z", "18 sept. 2026", "fr",
            0.93, 0.91, 0.91,
        ),
        seed(
            p, "fr_06", "Nicolas Petit", 5.0,
            "Excellent café au comptoir le matin et équipe toujours souriante. Les cannoli fourrés à la minute sont un pur bonheur.",
            None, None, None,
            "2026-11-20T08:50:00Z", "20 nov. 2026", "fr",
            0.92, 0.88, 0.92,
        ),
        seed(
            p, "fr_07", "Chloé Renaud", 5.0,
            "Un vrai coup de cœur : la glace figue-ricotta et l'amande grillée sont d'une justesse rare. Tout est propre, soigné et servi avec beaucoup de gentillesse.",
            None, None, None,
            "2026-08-30T18:05:00Z", "30 août 2026", "fr",
            0.94, 0.93, 0.94,
        ),
        seed(
            p, "fr_08", "Marc D.", 5.0,
            "Très bon café et glaces au top.",
            None, None, None,
            "2026-11-09T12:15:00Z", "9 nov. 2026", "fr",
            0.61, 0.20, 0.46,
        ),
        seed(
            p, "fr_09", "Isabelle Garnier", 4.0,
            "Glaces délicieuses et café très parfumé. Un peu d'attente le week-end car la boutique est toute petite, mais ça vaut la peine.",
            None, None, None,
            "2026-09-27T17:10:00Z", "27 sept. 2026", "fr",
            0.86, 0.79, 0.75,
        ),
        // French bad reviews (3)
        seed(
            p, "fr_10", "Thierry Blanc", 1.0,
            "Très déçu : café servi tiède dans une tasse ébréchée et plus aucune viennoiserie fraîche dès 10h30. Accueil froid quand nous avons fait la remarque.",
            Some("Very disappointed: coffee served lukewarm in a chipped cup and no fresh pastries left by 10:30 AM. Cold reception when we mentioned it."),
            Some("Nous sommes désolés pour cette expérience Thierry, nous avons immédiatement vérifié notre vaisselle et nos fournées."),
            Some("2026-10-22T10:00:00Z"),
            "2026-10-21T10:45:00Z", "21 oct. 2026", "fr",
            0.62, 0.60, 0.05,
        ),
        seed(
            p, "fr_11", "Sandrine V.", 2.0,
            "Portions minuscules pour le prix demandé et sorbet mangue beaucoup trop aqueux. Il y a bien meilleur dans le quartier.",
            None, None, None,
            "2026-09-03T16:30:00Z", "3 sept. 2026", "fr",
            0.57, 0.48, 0.11,
        ),
        seed(
            p, "fr_12", "Olivier Roux", 2.0,
            "Attente interminable au comptoir et erreur sur les parfums du cornet. Le personnel semblait complètement débordé ce samedi.",
            None, None, None,
            "2026-11-29T15:20:00Z", "29 nov. 2026", "fr",
            0.59, 0.52, 0.12,
        ),
    ]
}
