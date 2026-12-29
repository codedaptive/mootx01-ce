// autonomic_governor/drawer_confidence_spelling.rs
//
// The `drawer_confidence_spelling` function.

use locus_kit::provenance::Confidence;

/// The snapshot wire spelling of a drawer's confidence: the Swift case name.
pub(super) fn drawer_confidence_spelling(confidence: Confidence) -> &'static str {
    match confidence {
        Confidence::Null => "null",
        Confidence::Low => "low",
        Confidence::Medium => "medium",
        Confidence::High => "high",
        Confidence::Verified => "verified",
    }
}
