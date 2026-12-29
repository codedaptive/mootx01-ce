use super::DrawerMapping;
use locus_kit::adjectives::AdjectiveSensitivity;

impl DrawerMapping {
    /// Inverse of `sensitivity_label`. Returns `None` for unrecognised
    /// labels; the caller falls back to the `Normal` capture default.
    pub fn sensitivity_from_label(label: &str) -> Option<AdjectiveSensitivity> {
        match label {
            "normal" => Some(AdjectiveSensitivity::Normal),
            "elevated" => Some(AdjectiveSensitivity::Elevated),
            "restricted" => Some(AdjectiveSensitivity::Restricted),
            "secret" => Some(AdjectiveSensitivity::Secret),
            _ => None,
        }
    }
}
