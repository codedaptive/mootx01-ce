// `rejection_tier_of_label`: the decline-matrix tier of a withdrawn tunnel's
// label family.

use super::{CONFLICT_PROPOSAL_LABEL_PREFIX, TIER2_PROPOSAL_LABEL_PREFIX, TIER3_PROPOSAL_LABEL_PREFIX};

/// Decline-matrix tier of a withdrawn tunnel's label family, or `None`
/// when the label is outside the matrix (`hunter: …` and foreign
/// labels — a rejected textual guess is not a rejection of a typed
/// proof; the hunter's own dedup lives in the hunter).
pub fn rejection_tier_of_label(label: &str) -> Option<u8> {
    if label.starts_with(CONFLICT_PROPOSAL_LABEL_PREFIX) {
        Some(1)
    } else if label.starts_with(TIER2_PROPOSAL_LABEL_PREFIX) {
        Some(2)
    } else if label.starts_with(TIER3_PROPOSAL_LABEL_PREFIX) {
        Some(3)
    } else {
        None
    }
}
