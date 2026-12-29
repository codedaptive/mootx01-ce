// dataset_signatures/compute_top_k.rs — the top-K most-frequent values of one
// column in the sample.

use persistence_kit::types::{StorageRow, TypedValue};
use std::collections::BTreeMap;

use super::canonical_value_bytes;

/// Derive the top-K most-frequent values for `column_name` from `sampled_rows`.
///
/// Uses only the already-fetched sample — no additional query is issued.
/// When multiple values tie for the K-th rank, tie-breaking is by canonical
/// byte representation ascending (same order as the preimage sort), producing
/// a deterministic K-entry set for any fixed sample.
///
/// Rows missing `column_name` are silently skipped (not counted as null).
pub fn compute_top_k(
    column_name: &str,
    sampled_rows: &[StorageRow],
    k: usize,
) -> Vec<(TypedValue, u64)> {
    // Tally frequencies using canonical byte representation as the key.
    // Canonical bytes encode the type tag, so distinct types never collide.
    let mut tally: BTreeMap<Vec<u8>, (TypedValue, u64)> = BTreeMap::new();
    for row in sampled_rows {
        if let Some(value) = row.values.get(column_name) {
            let key = canonical_value_bytes(value);
            let entry = tally.entry(key).or_insert_with(|| (value.clone(), 0));
            entry.1 += 1;
        }
    }
    // Sort: frequency descending; ties broken by canonical bytes ascending.
    let mut sorted: Vec<(TypedValue, u64)> = tally.into_values().collect();
    sorted.sort_by(|a, b| {
        if a.1 != b.1 {
            return b.1.cmp(&a.1); // frequency descending
        }
        canonical_value_bytes(&a.0).cmp(&canonical_value_bytes(&b.0))
    });
    sorted.truncate(k);
    sorted
}
