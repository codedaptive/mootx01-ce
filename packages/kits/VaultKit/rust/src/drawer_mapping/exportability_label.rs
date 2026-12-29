use super::DrawerMapping;
use locus_kit::adjectives::AdjectiveExportability;

impl DrawerMapping {
    /// Frontmatter label for a drawer's exportability adjective. Inverse of
    /// `exportability_from_label`.
    pub fn exportability_label(e: AdjectiveExportability) -> &'static str {
        match e {
            AdjectiveExportability::Private => "private",
            AdjectiveExportability::Public => "public",
        }
    }
}
