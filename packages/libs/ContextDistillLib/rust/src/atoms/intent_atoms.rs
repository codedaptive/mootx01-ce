//! `intent_atoms`: the intent atoms of a source.

use super::intent_atoms_result::IntentAtomsResult;
use super::intent_atoms_with_peer_dialogue::intent_atoms_with_peer_dialogue;

/// Produce v22 intent-span atoms for `source`.
pub fn intent_atoms(source: &str) -> IntentAtomsResult {
    intent_atoms_with_peer_dialogue(source, false)
}
