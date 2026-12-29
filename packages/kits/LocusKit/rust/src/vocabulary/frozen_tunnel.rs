use super::tunnel_slots;
use substrate_lib::audit_gate::{freeze, Vocabulary, VocabularyError};

/// Freeze the private tunnel vocabulary separately from the drawer vocabulary.
pub(crate) fn frozen_tunnel() -> Result<Vocabulary, VocabularyError> {
    freeze(tunnel_slots())
}
