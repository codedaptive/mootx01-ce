//! Verification fixture for the GLK 1.5 → 1.6 index-composition column-drop
//! migration. Rust twin of Swift `IndexCompositionColumnDropMigrationTests.swift`.
//!
//! Tests:
//!   1. V1_5-stamped estate whose ledger records CorpusKitIndexState at v3
//!      and whose checkpoint row carries the column: after the capsule the
//!      column is gone, the row's other fields are intact, the ledger reads
//!      v4 and the estate is stamped V1_6.
//!   2. The same on an estate with NO CorpusKitIndexState ledger row (the
//!      composite-declaration shape every provisioned estate has): the
//!      ladder replays from version 0 and still drops the column.
//!   3. Idempotence: a second run leaves the ledger at v4 and the stamp at
//!      V1_6, and the row survives.
//!   4. StorageUnavailable: an unregistered handle returns the error variant.
//!   5. On a SQLite estate the column is physically gone (PRAGMA table_info)
//!      and the row survives; a second ladder replay does not error.
//!   6. V1_4-stamped estate: the chain runs the 1.4→1.5 capsule, this one,
//!      the 1.6→1.7 capsule and the 1.7→1.8 capsule, ending at CURRENT (gated
//!      on feature = "migration-v1-4-to-v1-5").

mod capsule;
// chain.rs's one test carries this gate; without it the module's imports would go unused.
#[cfg(feature = "migration-v1-4-to-v1-5")]
mod chain;
mod sqlite;
mod support;
