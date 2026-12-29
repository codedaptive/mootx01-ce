//! `IntentAtomsResult`: the atoms and turns of one source.

use std::collections::HashSet;
use serde_json::{Map, Value};
use super::intent_atom::IntentAtom;

/// Result of `intent_atoms`: all atoms, hard-required IDs, query-coverage IDs,
/// unsupported shapes, and mode details.
pub struct IntentAtomsResult {
    pub atoms: Vec<IntentAtom>,
    pub hard: HashSet<usize>,
    pub coverage: HashSet<usize>,
    pub unsupported: Vec<String>,
    pub mode: String,
    /// Mode-specific metadata spread into `selection_details` by the
    /// selection layer.  Mirrors the fifth element of Python's
    /// `_intent_atoms` return tuple (`mode_details` dict).
    pub mode_details: Map<String, Value>,
}
