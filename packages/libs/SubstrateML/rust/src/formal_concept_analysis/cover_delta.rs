//! `CoverDelta`: one cover delta between two emitted concepts.

use super::FormalAttribute;

/// One cover delta: `lowerIntent` plus `addedAttributes`, where
/// `lowerIntent` is the more-general concept's intent and
/// `addedAttributes` = `more_specific.intent − lowerIntent`.
/// Both fields are sorted and disjoint; `lowerIntent ∪ addedAttributes`
/// equals the more-specific concept's intent.
///
/// Cover deltas are STRUCTURAL — they describe the concept order in
/// the emitted set; they do not assert that every row carrying
/// `lowerIntent` also carries `addedAttributes`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CoverDelta {
    /// The more-general concept's intent (sorted, no duplicates).
    pub lower_intent: Vec<FormalAttribute>,
    /// `more_specific.intent − lower_intent` (sorted, non-empty).
    pub added_attributes: Vec<FormalAttribute>,
}
