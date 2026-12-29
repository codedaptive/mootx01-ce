//! `ReferenceExpansionLimits`'s constructors.

use super::reference_expansion_limits::ReferenceExpansionLimits;

impl ReferenceExpansionLimits {
    /// Creates expansion limits from explicit byte and ratio bounds.
    pub fn new(max_bytes: usize, max_ratio: usize) -> Self {
        Self { max_bytes, max_ratio }
    }

    /// Copies expansion bounds from the caller's settings without reading disk.
    pub fn from_settings(settings: &moot_product_identity::settings::ProductSettings) -> Self {
        Self::new(
            settings.context_distill_reference_expansion_max_bytes,
            settings.context_distill_reference_expansion_max_ratio,
        )
    }
}
