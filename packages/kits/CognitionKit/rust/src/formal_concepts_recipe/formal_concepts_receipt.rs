use substrate_ml::formal_concept_analysis::{FormalConcept, FormalContext};

/// Engine-native mining result, for callers that derive cover deltas or
/// implications from the same mined context.
pub struct FormalConceptsReceipt {
    pub raw_concepts: Vec<FormalConcept>,
    pub context: FormalContext,
    pub drawer_ids: Vec<String>,
}
