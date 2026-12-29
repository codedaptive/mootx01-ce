// reference_ext.rs: the `ext` bytes stored for a counts reference row.

use super::{growth_reference_ext, PersistedCountsReference, SUBSUMED_REFERENCE_EXT};

/// The `ext` bytes written for `row`: the subsumed marker when its subsumed bit
/// is set, else its growth terms, else none.
pub(super) fn reference_ext(row: &PersistedCountsReference) -> Option<Vec<u8>> {
    if row.is_subsumed() {
        return Some(SUBSUMED_REFERENCE_EXT.to_vec());
    }
    growth_reference_ext(&row.growth_term_digests)
}

#[cfg(test)]
#[path = "reference_ext_tests.rs"]
mod reference_ext_tests;
