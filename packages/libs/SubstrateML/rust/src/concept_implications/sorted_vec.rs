//! `sorted_vec`: a `BTreeSet` of attributes as a sorted `Vec`.

use std::collections::BTreeSet;
use crate::formal_concept_analysis::FormalAttribute;

/// Converts a `BTreeSet<FormalAttribute>` to a sorted `Vec<FormalAttribute>`.
/// Since `BTreeSet` is already sorted, this is a direct collect.
pub(super) fn sorted_vec(set: &BTreeSet<FormalAttribute>) -> Vec<FormalAttribute> {
    set.iter().cloned().collect()
}
