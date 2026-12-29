//! `DerivationSyncStorage` forwards to its base every `Storage` method whose
//! trait default would otherwise answer for the base: `merge_shard`,
//! `estimated_reclaimable_bytes`, `perform_maintenance`, `with_bulk_writes`,
//! `with_bulk_writes_options`, `with_indices_dropped`, `with_deferred_checkpoints`,
//! `encryption_pending`, `open_existing`, `table_exists`, `audit_table_exists`,
//! `schema_ledger_version_for`, `has_no_tables` and `checkpoint_wal`. Related inbound-wrapper forwarding coverage lives in
//! `packages/kits/LocusKit/rust/tests/storage_wrapper_forwarding.rs`. Without the forward
//! the trait default returns `FeatureGated` for a merge, a read-only
//! registration, a table-existence probe, an audit-table probe, a schema-ledger read
//! and a no-tables fact, 0 reclaimable bytes, the
//! "unsupported" no-op maintenance report, `NO_WAL` for a WAL checkpoint, false for encryption pending
//! (PersistenceKit ruling R-40), runs a bracket's block without the base's
//! checkpoint policy, drops the caller's bulk-write options to run the plain
//! bracket, and runs an index window's block with the indices kept and the base
//! never reached. A shard merge through the wrapper over
//! a SQLite estate copies the shard's rows; a recording base (`Recording`)
//! sees each forwarded call arrive with the caller's arguments.
//!
//! Pieces: the SQLite shard merge in `sqlite_merge`; the merge, checkpoint,
//! maintenance and bracket forwards in `write_and_maintenance`; the probe and
//! registration forwards in `probes`; `Recording` and its builders in `support`.

mod count_grouped;
mod probes;
mod sqlite_merge;
mod support;
mod upgrade_attach;
mod write_and_maintenance;
