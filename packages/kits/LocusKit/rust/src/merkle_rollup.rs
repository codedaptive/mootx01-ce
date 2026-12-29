//! Merkle content-integrity rollup: room → wing → estate (NT-L3).
//!
//! After a drawer write, the rollup recomputes the affected subtree:
//!   0. Chest root (ADR-027 D1), when the drawer sits in a chest:
//!      MerkleHash.interior over the chest's active drawers.
//!   1. Room root: MerkleHash.interior over the room's direct drawers, or
//!      the fold over its chests' stored roots when it has chests.
//!   2. Wing root: MerkleHash.interior over the wing's room roots.
//!   3. Estate root: MerkleHash.interior over the wing roots.
//!
//! Content hashes are read from the `content_hash` column when stored
//! (by the hash-on-write hook). For rows without a stored hash (NULL),
//! a leaf hash is computed on-demand from the drawer's content.

mod deterministic_uuid;
mod estate_merkle_roots;
mod estate_node_store_ref;
mod estate_recompute_until;
mod estate_rollup_batch;
mod estate_rollup_levels;
mod estate_snapshot;
mod recompute_outcome;
#[cfg(test)]
mod tests;

pub use persistence_kit::snapshot_registry::{SnapshotAttestation, SnapshotId, SnapshotRecord};
pub use self::recompute_outcome::RecomputeOutcome;
pub(crate) use self::deterministic_uuid::deterministic_uuid;
