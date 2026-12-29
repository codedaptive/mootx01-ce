//! GLK estate-format 1.4 → 1.5 migration capsule.
//!
//! The vector tier's kit ids are stored values: one row each in PersistenceKit's
//! schema-version ledger in every populated estate. A store that finds no ledger
//! row under its declared id treats the estate as version 0 and replays its
//! ladder from the start. On the v6 layout that replay rebuilds `vectors`
//! through a copy table that folds every row's generation to 0, and fails when
//! a serving and a shadow row share a key. This capsule moves both rows to their
//! current ids through `Storage::rename_schema_kit` (PERSISTENCEKIT_SPEC I-7a),
//! keeping version and applied-at, then stamps the estate format V1_5
//! (GENIUSLOCUSKIT_SPEC I-24).
//!
//! Placement in the chain: the rewrite runs before every older capsule (the
//! 1.0→1.1 capsule opens the vector store). The V1_5 stamp is written after
//! every older capsule has run, so a crash mid-chain never leaves an estate
//! stamped V1_5 with an older capsule's work undone.
//! `run_migration_chain` calls `rewrite_storage_ledger_kit_ids` first and
//! `run_storage_ledger_kit_id_migration` last. Both run before
//! `wire_substores`, which is where the renamed store opens.
//!
//! The (old, new) pairs come from the kit that owns the ids: SynapseKit's
//! `FORMER_KIT_IDS` (oldest first) and `KIT_ID` on `VectorStore` and
//! `VectorRepresentationClaims`, so the capsule, the stores' own
//! `prepare_schema_ledger` open-time rename, and the ledger id a migrated
//! estate carries all read one source. This capsule covers the first rename
//! of the tier (`FORMER_KIT_IDS[0]`); a later rename appends to
//! `FORMER_KIT_IDS` and needs its own capsule.
//!
//! Migration steps (all idempotent):
//!   1. Rewrite each ledger pair in `STORAGE_LEDGER_KIT_ID_RENAMES`; a pair
//!      with no old row is a no-op, a pair with rows under both ids is
//!      reported and left as it is.
//!   2. Stamp the estate format V1_5.
mod storage_ledger_kit_id_migration_error;
mod storage_ledger_kit_id_migration_ext;
mod storage_ledger_kit_id_migration_report;
mod storage_ledger_kit_id_rename;
mod storage_ledger_kit_id_renames;
mod storage_ledger_kit_id_renames_const;

pub use storage_ledger_kit_id_migration_error::StorageLedgerKitIdMigrationError;
pub use storage_ledger_kit_id_migration_ext::StorageLedgerKitIdMigrationExt;
pub use storage_ledger_kit_id_migration_report::StorageLedgerKitIdMigrationReport;
pub use storage_ledger_kit_id_rename::StorageLedgerKitIdRename;
pub use storage_ledger_kit_id_renames::StorageLedgerKitIdRenames;
pub use storage_ledger_kit_id_renames_const::STORAGE_LEDGER_KIT_ID_RENAMES;
