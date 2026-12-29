//! The FDC code-state classifier.
//!
//! An FDC code string presented to `classify_lattice_code` is one of three
//! things:
//!
//!   - `Malformed`  — the string does not match the FDC code grammar.
//!   - `Known`      — well-formed and present in the caller's bound canon
//!                    (the `known_codes` set passed by the caller).
//!   - `Pending`    — well-formed but not in the caller's bound canon.
//!                    Accepted, stored, and round-tripped intact; it
//!                    classifies as `Known` against a known set that holds it.
//!
//! The grammar (`LatticeCodeGrammar::is_well_formed`) matches
//! `lattice_lib::is_well_formed` (EIDETICLIB_SPEC I-8).
//!
//! This module has no lattice_lib import: the grammar check is pure-string
//! arithmetic. `classify_lattice_code`, exported by this module, classifies
//! a code without loading the FDC reference data; `lib.rs` re-exports it.

use serde::{Deserialize, Serialize};

mod classify_lattice_code;
mod lattice_code_grammar;
mod lattice_code_grammar_impl;
mod lattice_code_state_impl;

pub use classify_lattice_code::classify_lattice_code;
pub use lattice_code_grammar::LatticeCodeGrammar;

/// The state a candidate FDC code string is in relative to a bound canon.
///
/// Derives `Serialize` and `Deserialize`, so a Pending code round-trips
/// intact through storage (EIDETICLIB_SPEC I-7). The wire form is adjacently
/// tagged: a `state` key holds the variant name and a `code` key holds the string.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(tag = "state", content = "code", rename_all = "camelCase")]
pub enum LatticeCodeState {
    /// The string does not match the FDC code grammar. The associated
    /// value preserves the original input for error reporting.
    Malformed(String),

    /// Well-formed and present in the bound canon. The associated value
    /// is the code itself; resolution to a label/entry is performed by
    /// the consumer through their LatticeLib canon.
    Known(String),

    /// Well-formed but not present in the bound canon: the pending
    /// state. Consumers must accept and round-trip the code intact; it
    /// classifies as `Known` against a known set that contains it.
    Pending(String),
}

#[cfg(test)]
mod lattice_code_state_tests;
