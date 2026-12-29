// maintenance_decision/outcome.rs
//
// The `Outcome` struct.

use std::collections::BTreeSet;

use super::Decision;

/// The cycle's decisions. `emitted` is in scan order (audit, forbidden,
/// decay, tombstone, byReference); the `*_candidates` / `*_drifts` counts
/// are crossers (counted whether or not the B-4 dedup suppressed them —
/// matching the daemon's report semantics).
#[derive(Clone, Debug, PartialEq)]
pub struct Outcome {
    pub emitted: Vec<Decision>,
    pub suppressed_duplicates: usize,
    pub decay_candidates: usize,
    pub tombstone_candidates: usize,
    pub by_reference_drifts: usize,
    pub updated_proposed_keys: BTreeSet<String>,
}
