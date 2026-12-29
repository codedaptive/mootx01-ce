use locus_kit::adjectives::AdjectiveSensitivity;

/// Derive sensitivity from a label string. Returns `Normal` for absent/unknown labels.
pub(super) fn sensitivity_from_label(label: Option<&str>) -> AdjectiveSensitivity {
    match label {
        Some("elevated") => AdjectiveSensitivity::Elevated,
        Some("restricted") => AdjectiveSensitivity::Restricted,
        Some("secret") => AdjectiveSensitivity::Secret,
        _ => AdjectiveSensitivity::Normal,
    }
}
