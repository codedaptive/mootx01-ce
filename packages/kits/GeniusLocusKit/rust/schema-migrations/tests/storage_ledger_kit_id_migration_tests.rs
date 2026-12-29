//! Verification fixture for the GLK 1.4 → 1.5 storage-ledger kit-id
//! migration. Rust twin of Swift `StorageLedgerKitIDMigrationTests.swift`.
//!
//! Tests:
//!   1. V1_4-stamped estate carrying the two old rows: after the capsule the
//!      rows carry the new ids at the same versions, the old ids have no
//!      row, a bystander row is untouched, and the estate is stamped V1_5.
//!   2. Idempotence: a second run reports `NoRow` for both pairs and leaves
//!      the stamp at V1_5.
//!   3. An estate with no vector rows: `NoRow` for both pairs, nothing
//!      created, stamped V1_5.
//!   4. Rows under both ids: both left as they are and reported as
//!      `Conflict`; the stamp still advances.
//!   5. StorageUnavailable: an unregistered handle returns the error variant.
//!   6. Full chain from V1_0 carrying the old rows ends at CURRENT (the
//!      rewrite runs before the 1.0→1.1 capsule, which opens the vector
//!      store, and the 1.5→1.6 capsule writes the final stamp).
//!      (Gated on feature = "migration-v1-0-to-v1-1".)
//!   7. The capsule's pairs are the frozen literals, and the new ids are what
//!      the vector tier's stores declare.
//!   8. On a SQLite estate a pre-rename runtime left behind, the renamed
//!      store's ladder finds its row after the capsule and nothing runs;
//!      without the capsule the ladder replays from version 0: v5→v6
//!      rebuilds `vectors` and folds every row's generation to 0, and the
//!      ledger keeps a duplicate row under the old id (the failure, observed).

mod capsule;
// chain.rs's one test carries this gate; without it the module's imports would go unused.
#[cfg(feature = "migration-v1-0-to-v1-1")]
mod chain;
mod pairs;
mod sqlite_wire;
mod support;
