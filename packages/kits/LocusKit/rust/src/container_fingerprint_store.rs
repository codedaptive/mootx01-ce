//! Per-container bitmap aggregates.
//!
//! ## OR aggregate (adjectiveOR, operationalOR, provenanceOR)
//!
//! For each container the bitwise OR of every active drawer's three bitmap
//! fields. Recall filter ordering (§ 7.9.4 step 1) tests these before any
//! per-row scan: a container whose OR lacks a required bit holds no matching
//! row and is pruned. Soundness: a bit left set after the only row carrying
//! it was withdrawn is a harmless over-approximation — extra set bits forgo
//! a prune but never prune a container that holds a match. The estate ORs
//! each capture in; bit-clearing mutations need no synchronous fix; rebuild
//! at open tightens the over-approximation.
//!
//! ## AND aggregate (operationalAND)
//!
//! For each container the bitwise AND of every active drawer's
//! `operationalBitmap`. This is an under-approximation (lower bound): a
//! false-absent bit is safe (room scanned unnecessarily), but a false-present
//! bit is UNSAFE (room skipped with eligible work). The fold starts at -1
//! (AND identity, every bit set), the AND of an empty set. A container with no
//! active drawer keeps -1, which is harmless because it has no eligible work.
//! The distillation sweep checks `(operationalAND & (1<<19)) != 0` to skip
//! rooms whose every drawer carries bit 19 (`HAS_CURRENT_REPRESENTATION`).
//! `rebuild_all` at estate open recomputes the AND for every container that
//! holds an active drawer, raising stale under-approximations. Capture OR-ins
//! lower the AND (always safe). Distillation set-events cannot raise the AND
//! by invariant: only a rebuild (`rebuild_room` or `rebuild_all`) raises a bit.
//! Bit-clear events on live drawers call `and_in_operational` immediately.
//!
//! ## Concurrent writers (LOCUSKIT_SPEC B-7b)
//!
//! More than one writer updates these rows at once: the estate's captures,
//! a `DrawerStore` wrapper's own store over the same storage, another
//! process on the same SQLite file or PostgreSQL schema. Each OR-in and
//! AND-in of one row is therefore one storage transaction (`update_row`),
//! never a read and a later separate write: a lost OR leaves a bit unset that
//! a drawer carries (a container wrongly pruned), a lost AND leaves a bit set
//! that a drawer lacks (a room wrongly skipped). The rebuilds replace whole
//! rows on purpose and are not covered by this rule.
//!
//! ## Sync store, explicit time
//!
//! This type is a sync `struct`. The persistence-kit trait surface is sync,
//! so this type is sync too. Atomicity of an update comes from the storage
//! transaction, not from this type. Methods return `Result<T, LocusKitError>`.
//!
//! Mutating methods take an explicit `now: i64` argument in epoch milliseconds, the
//! unit of every estate verb's `now`. Every computation
//! passes `now` as a parameter and never reads a clock.

use crate::drawer::Drawer;
use crate::error::LocusKitError;
use crate::schema;
// Substrate primitives (OR-reduce, Fingerprint256) come from substrate_types.
// Do not reimplement them in this module.
use persistence_kit::predicate::{OrderClause, OrderDirection, StoragePredicate};
use persistence_kit::error::StorageError;
use persistence_kit::storage::{with_transaction, IsolationLevel, Storage};
use persistence_kit::types::{Column, StorageRow, TypedValue};
use std::collections::BTreeMap;
use std::sync::Arc;
use substrate_types::fingerprint256::Fingerprint256;
use substrate_types::or_reduce;

mod container_fingerprint;
mod container_fingerprint_inherent;
mod table;
mod room_level_entry;
mod container_fingerprint_store_struct;
mod container_fingerprint_store_open;
mod container_fingerprint_store_read;
mod container_fingerprint_store_incremental;
mod container_fingerprint_store_update_row;
mod container_fingerprint_store_rebuild_room;
mod container_fingerprint_store_rebuild_all;
mod container_fingerprint_store_put;
mod row_predicate;
mod row_values;
mod fingerprint_from_row;

pub use container_fingerprint::ContainerFingerprint;
use table::TABLE;
pub use room_level_entry::RoomLevelEntry;
pub use container_fingerprint_store_struct::ContainerFingerprintStore;
use row_predicate::row_predicate;
use row_values::row_values;
use fingerprint_from_row::fingerprint_from_row;

#[cfg(test)]
mod tests;
