//! Verification fixture for the GLK 1.6 → 1.7 whole-record float vacuum
//! migration. Rust twin of Swift `WholeRecordFloatVacuumMigrationTests.swift`.
//!
//! Fixture: an estate stamped V1_6 whose `vectors` table carries binary rows
//! (kind 0), whole-record float rows (kind 1) and Arctic span rows (kind 2),
//! one `hnsw_graph` row, and the corpus-kit representation claims on lanes
//! 0 and 1.
//!
//! Tests:
//!   1. After the capsule: kind 1 and the graph rows are gone, the kind 0
//!      and kind 2 counts are unchanged, the lane-1 claim is released and
//!      the lane-0 claim kept, the estate is stamped V1_7, the report carries
//!      the counts, and the binary lane returns the same ordered ids as
//!      before.
//!   2. Idempotence: a second run deletes nothing, releases nothing and
//!      leaves the stamp at V1_7.
//!   3. The format values are pinned: V1_7 keeps its (1, 7) identity, above
//!      V1_6 and below CURRENT.

//!   4. On a SQLite estate the `.vec` sidecar is rewritten by the capsule and
//!      a fresh store loads it without a rebuild.
//!   5. V1_5-stamped estate: the chain runs the 1.5 → 1.6 capsule and then
//!      this one, ending at CURRENT (gated on feature = "migration-v1-5-to-v1-6").
//!   6. StorageUnavailable: an unregistered handle returns the error variant.
//!   7. An estate whose manifest names a
//!      whole-record provider keeps its rows and is still stamped V1_7; the
//!      span encoder value vacuums like the default ensemble.
//!   8. V1_7-stamped estate: the chain's `found < V1_7` guard skips this
//!      capsule, so the float rows, the graph row and the lane-1 claim survive
//!      the chain and the estate still ends at CURRENT (gated on
//!      feature = "migration-v1-7-to-v1-8", which compiles the chain).

mod capsule;
// Each test in chain.rs carries one of these gates; with neither on, the module's imports would go unused.
#[cfg(any(feature = "migration-v1-5-to-v1-6", feature = "migration-v1-7-to-v1-8"))]
mod chain;
mod manifest;
mod shared_store;
mod sqlite;
mod support;
