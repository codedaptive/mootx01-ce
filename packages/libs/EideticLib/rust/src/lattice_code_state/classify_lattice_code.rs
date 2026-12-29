use std::collections::HashSet;

use super::{LatticeCodeGrammar, LatticeCodeState};

/// Classifies a candidate FDC code string against the grammar and a supplied
/// known-code set, without loading the FDC reference data.
///
/// - If the code fails the grammar: `LatticeCodeState::Malformed(code)`.
/// - If the code is in `known_codes`: `LatticeCodeState::Known(code)`.
/// - Otherwise: `LatticeCodeState::Pending(code)`.
pub fn classify_lattice_code(code: &str, known_codes: &HashSet<String>) -> LatticeCodeState {
    if !LatticeCodeGrammar::is_well_formed(code) {
        return LatticeCodeState::Malformed(code.to_string());
    }
    if known_codes.contains(code) {
        return LatticeCodeState::Known(code.to_string());
    }
    LatticeCodeState::Pending(code.to_string())
}

#[cfg(test)]
mod classify_lattice_code_tests;
