//! The normalised term set of an atom; mirrors the atoms module's helper.

use std::collections::HashSet;
use crate::atoms::IntentAtom;
use crate::terms::normalized_terms;

/// Return the set of normalised terms for `atom.text`.
/// Mirrors Python `_atom_terms(atom) = set(_normalized_terms(atom.text))`.
pub(super) fn atom_terms(atom: &IntentAtom) -> HashSet<String> {
    normalized_terms(&atom.text).into_iter().collect()
}
