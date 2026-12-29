//! LOCUSKIT_SPEC § 5, Gated column writes: `gated_column_write` reads the
//! stored row inside its write transaction, so a write that commits between the
//! read and the update cannot slip a value past the gate; `expunge_gated` and
//! `reanchor_gated` read theirs the same way.
//! The race is staged deterministically: a storage wrapper commits a peer's
//! write to the drawer at the moment the gated write opens its transaction,
//! after any read made before it.
use super::*;
use persistence_kit::error::StorageResult;
use persistence_kit::schema::SchemaDeclaration;
use persistence_kit::storage::{SchemaKitRenameOutcome, StorageTransaction};

mod placement_race_tests;

mod test_support;
use test_support::*;

mod gated_read_race_tests;
mod tombstone_unlock_tests;
mod expunge_sibling_tests;
mod synced_bit_31_tests;
mod fact_identity_cluster_tests;
