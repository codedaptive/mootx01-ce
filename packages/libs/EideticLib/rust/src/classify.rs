use std::collections::HashSet;

use crate::{classify_lattice_code, LatticeCodeState};

/// Classifies a candidate FDC code string against the grammar and a
/// supplied known-code set, without loading the FDC reference data.
///
/// Delegates to `classify_lattice_code`, which is re-exported at the crate root.
pub fn classify(code: &str, known_codes: &HashSet<String>) -> LatticeCodeState {
    classify_lattice_code(code, known_codes)
}

#[cfg(test)]
mod classify_tests;
