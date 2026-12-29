// autonomic_governor/drawer_trust_spelling.rs
//
// The `drawer_trust_spelling` function.

use locus_kit::adjectives::Trust;

/// The snapshot wire spelling of a drawer's trust tier: the Swift case name.
pub(super) fn drawer_trust_spelling(trust: Trust) -> &'static str {
    match trust {
        Trust::Verbatim => "verbatim",
        Trust::Observed => "observed",
        Trust::Imported => "imported",
        Trust::Canonical => "canonical",
        Trust::Derived => "derived",
        Trust::Proposed => "proposed",
        Trust::Ambient => "ambient",
    }
}
