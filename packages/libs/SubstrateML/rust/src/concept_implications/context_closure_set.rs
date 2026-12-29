//! `context_closure_set`: a context closure as a `BTreeSet`.

use std::collections::BTreeSet;
use crate::formal_concept_analysis::{FormalAttribute, FormalContext};

/// Computes the context closure of `attrs` as a `BTreeSet`.
///
/// Uses `FormalContext::closure` (which returns a sorted `Vec`) and converts
/// to a `BTreeSet` for set operations.
pub(super) fn context_closure_set(
    context: &FormalContext,
    attrs: &BTreeSet<FormalAttribute>,
) -> BTreeSet<FormalAttribute> {
    let attrs_vec: Vec<FormalAttribute> = attrs.iter().cloned().collect();
    context.closure(&attrs_vec).into_iter().collect()
}
