use super::union_slots;
use substrate_lib::audit_gate::{freeze, Vocabulary, VocabularyError};

/// Freeze the union into a `Vocabulary` for arming the gate.
pub fn frozen() -> Result<Vocabulary, VocabularyError> {
    freeze(union_slots())
}
