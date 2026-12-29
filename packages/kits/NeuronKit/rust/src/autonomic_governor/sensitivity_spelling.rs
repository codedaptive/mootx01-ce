// autonomic_governor/sensitivity_spelling.rs
//
// The `sensitivity_spelling` function.

use locus_kit::adjectives::AdjectiveSensitivity;

/// The snapshot wire spelling of a sensitivity tier, for drawers and tunnels.
pub(super) fn sensitivity_spelling(sensitivity: AdjectiveSensitivity) -> &'static str {
    match sensitivity {
        AdjectiveSensitivity::Normal => "normal",
        AdjectiveSensitivity::Elevated => "elevated",
        AdjectiveSensitivity::Restricted => "restricted",
        AdjectiveSensitivity::Secret => "secret",
    }
}
