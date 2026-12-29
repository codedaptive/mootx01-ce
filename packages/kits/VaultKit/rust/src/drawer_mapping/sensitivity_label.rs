use super::DrawerMapping;
use locus_kit::adjectives::AdjectiveSensitivity;

impl DrawerMapping {
    // MARK: - Sensitivity frontmatter labels

    /// Canonical frontmatter label for each sensitivity tier. The labels are a
    /// fixed contract so vaults round-trip across implementations.
    pub fn sensitivity_label(s: AdjectiveSensitivity) -> &'static str {
        match s {
            AdjectiveSensitivity::Normal => "normal",
            AdjectiveSensitivity::Elevated => "elevated",
            AdjectiveSensitivity::Restricted => "restricted",
            AdjectiveSensitivity::Secret => "secret",
        }
    }
}
