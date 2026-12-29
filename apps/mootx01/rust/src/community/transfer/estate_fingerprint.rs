//! `estate_fingerprint`: the estate's occupied lineages as one hash.

use std::collections::HashSet;

use sha2::{Digest, Sha256};
use uuid::Uuid;

/// Lowercase SHA-256 hex of the occupied lineage ids, each lowercase and
/// hyphenated, sorted and joined by `,` (Swift `estateFingerprint`). A plan
/// carries it, so any lineage added or removed since the plan makes it stale.
pub(super) fn estate_fingerprint(occupied: &HashSet<Uuid>) -> String {
    let mut ids: Vec<String> = occupied.iter().map(Uuid::to_string).collect();
    ids.sort();
    Sha256::digest(ids.join(",").as_bytes()).iter().map(|byte| format!("{byte:02x}")).collect()
}

#[cfg(test)] #[path = "estate_fingerprint_tests.rs"] mod tests;
