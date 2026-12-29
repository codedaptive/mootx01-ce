use super::DrawerMapping;
use locus_kit::adjectives::AdjectiveExportability;

impl DrawerMapping {
    /// Inverse of `exportability_label`. Returns `None` for unrecognised
    /// labels; the import caller then applies its policy default (public for
    /// already-public palace sources).
    pub fn exportability_from_label(label: &str) -> Option<AdjectiveExportability> {
        match label {
            "private" => Some(AdjectiveExportability::Private),
            "public" => Some(AdjectiveExportability::Public),
            _ => None,
        }
    }
}
