// `FactExtractionSourceStatus`: one source's fact-extraction state from its
// checkpoint.

use fact_extraction_kit::FactExtractionOutcome as Outcome;

/// One source's fact-extraction state, from the duty's checkpoint for it:
/// the outcome, the reason it recorded (empty when none) and the recipe it
/// was extracted under.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FactExtractionSourceStatus {
    pub outcome: Outcome,
    pub reason: String,
    pub recipe_id: String,
}
