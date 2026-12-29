use super::*;

/// The vocabulary the demotion and re-grade are admitted against: the
/// substrate basis (state, sensitivity, exportability, trust, flags) and
/// [`access_floor_slot`], so both events record the floor they set through the
/// gate (LOCUSKIT_SPEC § FACT_SOURCE_REGRADE, Scope, Accepted facts; Audit,
/// Verb). Static and
/// known-valid.
pub fn demotion_vocabulary() -> Result<Vocabulary, VocabularyError> {
    audit_gate::freeze(vec![access_floor_slot()])
}
