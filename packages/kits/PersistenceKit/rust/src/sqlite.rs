//! SQLite backend. One `rusqlite::Connection` per estate, serialized behind a
//! `Mutex` (a real shared DB handle, not an actor emulation). Schema DDL,
//! the closed predicate algebra, and the value codec follow PERSISTENCEKIT_SPEC.
//!
//! Implements RowStore, BlobStore, AuditLog, and StorageObserver plus
//! schema/migrations/generated-columns/append-only. The backend owns no
//! vector-search engine; it accommodates vector workloads' storage needs
//! through RowStore/BlobStore.
//!
//! Over 150 lines: the module root, one `mod` line and its `use` line per item file under `sqlite/`.

use std::collections::{BTreeMap, BTreeSet};
use std::str;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::{Arc, Mutex, PoisonError};
use crate::timestamp::{format_iso8601, parse_iso8601};
use crate::tx_coordinator::TxCoordinator;
use std::time::Duration;
use rusqlite::config::DbConfig;
use rusqlite::types::{Value as SqlValue, ValueRef};
use rusqlite::{params_from_iter, Connection, OptionalExtension};
use substrate_types::hlc::HLC;
use uuid::Uuid;
use crate::{
    AeadProvider, AesGcmAeadProvider, AuditEvent, AuditLog, BackendConfiguration, BlobStore,
    BulkWriteOptions, CachingRowStore, ColumnType, EstateConfiguration, EstateEncryptionConfig,
    ChangeOrigin, IndexDeclaration, IsolationLevel, OrderClause, OrderDirection, RowHandle,
    RowKey, RowStore, SchemaDeclaration, SchemaKitRenameOutcome, SchemaLedgerVersion, Storage,
    StorageError,
    StorageEvent, StorageObserver, StoragePredicate, StorageResult, StorageRow,
    StorageTransaction, TableChange, TableDeclaration, TypedValue,
};
use crate::error::{validate_projected_columns, validate_sql_identifier, validate_text_predicate_columns};
use crate::schema::{check_projected_read, validate_kit_id};
use crate::observer::{BlobChange, BlobEvent, BlobObserverHub};
use crate::sql_quoting::{quote_identifier, quote_string_literal};
use crate::inventory_snapshot::{
    inventory_snapshot_columns, InventorySnapshot, InventorySnapshotBuilder, InventorySnapshotError, InventorySnapshotLimits,
    InventorySnapshotResult, INVENTORY_SNAPSHOT_DRAWERS_TABLE, INVENTORY_SNAPSHOT_NODES_TABLE,
};

// The index-drop window (`Storage::with_indices_dropped`).
mod with_indices_dropped;
// The bulk-write bracket (`Storage::with_bulk_writes`, `Storage::with_bulk_writes_options`).
mod with_bulk_writes;
// The opted-in bulk-write bracket's `synchronous` relax and restore.
mod bulk_write_durability;
// The deferred-checkpoint window (`Storage::with_deferred_checkpoints`).
mod with_deferred_checkpoints;
// One WAL checkpoint on demand (`Storage::checkpoint_wal`).
mod checkpoint_wal;
// Test seam: a panic that poisons the connection lock (`SqliteStorage::panic_holding_connection_lock`).
#[cfg(any(test, feature = "test-support"))]
mod panic_holding_connection_lock;
// Test seam: the next index-drop window statement fails (`SqliteStorage::fail_next_window_statement`).
#[cfg(any(test, feature = "test-support"))]
mod fail_next_window_statement;
// Test seam: the next synchronous restores fail (`SqliteStorage::fail_next_synchronous_restores`).
#[cfg(any(test, feature = "test-support"))]
mod fail_next_synchronous_restores;
// The admission open (PERSISTENCEKIT_SPEC B-35).
mod admission;
use admission::OpenPhase;
pub use admission::{SqliteEstateFileState, SqliteJournalFormat};
// Test seam: the open-step hook's steps (`SqliteStorage::with_open_step_hook`).
#[cfg(any(test, feature = "test-support"))]
pub use admission::SqliteOpenStep;
// The `main` base-table lookup (`table_exists`, `audit_table_exists`, the ledger probe).
mod main_base_table_exists;
use main_base_table_exists::main_base_table_exists;
// The configured cache_size and temp_store PRAGMAs.
mod cache_temp_store;
use cache_temp_store::apply_cache_and_temp_store;
mod apply_synchronous;
use apply_synchronous::apply_synchronous;
// Test seam: `pragma_i64` on SqliteStorage and SqliteShard.
#[cfg(any(test, feature = "test-support"))]
mod pragma_i64;
// Test seam: the connection's `PRAGMA synchronous` (`SqliteStorage::synchronous_level`).
#[cfg(any(test, feature = "test-support"))]
mod synchronous_level;

// ─────────────────────────────────────────────────────────────────────
// Value codec — TypedValue <-> SQLite. UUIDs bind as uppercase TEXT;
// timestamps bind as ISO-8601 TEXT (the date invariant).
// ─────────────────────────────────────────────────────────────────────

mod native_type;
use native_type::*;
mod typed_value_array_to_json;
use typed_value_array_to_json::*;
mod base64_encode;
use base64_encode::*;
mod to_sql;
use to_sql::*;
mod unpack_hlc;
use unpack_hlc::*;
mod read_value;
use read_value::*;
mod skipped_cell;
use skipped_cell::skipped_cell;
mod attach_shard;
use attach_shard::*;
mod sqlite_shard;
pub use sqlite_shard::SqliteShard;
mod sqlite_shard_operations;
mod map_sql_err;
use map_sql_err::*;
mod bound_statement;
pub(crate) use bound_statement::BoundStatement;
mod statement_outcome;
pub(crate) use statement_outcome::StatementOutcome;
mod run_bound_statements;
mod sqlite_ledger_row_version;
use sqlite_ledger_row_version::*;

// ─────────────────────────────────────────────────────────────────────
// DDL and schema emission.
// ─────────────────────────────────────────────────────────────────────

mod storage_tables_ddl;
use storage_tables_ddl::*;
mod audit_table;
use audit_table::AUDIT_TABLE;
mod audit_index;
use audit_index::AUDIT_INDEX;
mod audit_chrono_index;
use audit_chrono_index::AUDIT_CHRONO_INDEX;
mod default_literal_sql;
use default_literal_sql::*;
mod create_table_sql;
use create_table_sql::*;
mod append_only_triggers;
use append_only_triggers::*;
mod create_index_sql;
use create_index_sql::*;

// ─────────────────────────────────────────────────────────────────────
// Predicate compilation.
// ─────────────────────────────────────────────────────────────────────

mod compile_predicate;
use compile_predicate::*;

// ─────────────────────────────────────────────────────────────────────
// Observer registry. Not conformance-gated; emits row and blob changes so downstream watchers wake.
// ─────────────────────────────────────────────────────────────────────

mod observer_registry;
use observer_registry::*;

// ─────────────────────────────────────────────────────────────────────
// Storage assembly.
// ─────────────────────────────────────────────────────────────────────

mod table_declaration_undo;
use table_declaration_undo::*;
mod inner;
pub(crate) use inner::Inner;
mod inner_require_activated;
mod inner_require_transaction_allowed;
mod inner_refuse_inside_read_snapshot;
mod inner_checkpoint_pages;
mod inner_run_write;
mod inner_nesting;
mod inner_nest_rollback;

// Transaction bracket ownership and the foreign-write gate live in
// `crate::tx_coordinator`, shared with the InMemory backend. Every bracket opener
// on `SqliteStorage` claims `tx_coord` before touching `Inner`, and every row, audit and blob
// writer takes a `WriteTurn` before locking `Inner`.

mod sqlite_storage;
pub use sqlite_storage::SqliteStorage;
mod sqlite_storage_test_seams;
#[cfg(feature = "test-support")]
mod sqlite_storage_statement_recorder;
mod sqlite_storage_new;
mod sqlite_backend_of;
use sqlite_backend_of::*;
mod busy_timeout_of;
use busy_timeout_of::*;
mod busy_timeout_failure;
use busy_timeout_failure::*;
mod lstat_refusing_symlink;
pub(crate) use lstat_refusing_symlink::lstat_refusing_symlink;
mod disable_double_quoted_strings;
use disable_double_quoted_strings::*;
mod apply_whole_file_key;
use apply_whole_file_key::*;
mod apply_connection_pragmas;
use apply_connection_pragmas::*;
mod pragma_error;
use pragma_error::*;
mod run_deferred_setup;
use run_deferred_setup::*;
mod require_wal_journal_mode;
use require_wal_journal_mode::*;
mod assemble_storage;
use assemble_storage::*;
mod restore_table_declarations;
use restore_table_declarations::*;
mod register_table_declarations;
use register_table_declarations::*;
mod apply_schema;
mod has_no_tables;
use has_no_tables::*;
mod refuse_non_persistence_kit_store;
use refuse_non_persistence_kit_store::*;
mod refuse_old_storage_layout;
use refuse_old_storage_layout::*;
mod storage_layout_version;
use storage_layout_version::*;
mod open_existing_schema;
use open_existing_schema::open_existing_schema;
mod require_current_storage_layout;
use require_current_storage_layout::*;
use apply_schema::*;
mod stamp_storage_layout;
use stamp_storage_layout::*;
mod record_ledger_version;
use record_ledger_version::*;
mod column_exists;
use column_exists::*;
mod in_one_level;
use in_one_level::*;
mod apply_migration_operation;

mod rebuild_table;
use rebuild_table::*;
mod wal_sizing;
use wal_sizing::*;
mod bulk_write_wal_pages;
pub use bulk_write_wal_pages::BULK_WRITE_WAL_PAGES;
mod sqlite_storage_counters;
mod impl_storage_for_sqlite_storage;
mod open_atomically;
mod read_snapshot;
mod capture_sqlite_inventory_snapshot;
use capture_sqlite_inventory_snapshot::*;
mod sqlite_snapshot_raw_lower_bound_bytes;
use sqlite_snapshot_raw_lower_bound_bytes::*;
mod sqlite_snapshot_row_count;
use sqlite_snapshot_row_count::*;
mod sqlite_snapshot_rows;
use sqlite_snapshot_rows::*;
mod maintenance_file_bytes;
use maintenance_file_bytes::*;
mod volume_directory;
use volume_directory::*;
#[cfg(any(test, unix))]
mod bytes_from_blocks;
#[cfg(any(test, unix))]
#[cfg_attr(not(unix), allow(unused_imports))]
use bytes_from_blocks::*;
mod volume_capacity_reader;
use volume_capacity_reader::*;
mod system_volume_capacity_reader;
use system_volume_capacity_reader::*;
pub(crate) mod maintenance_volume_available_bytes;
use maintenance_volume_available_bytes::*;
#[cfg(target_os = "macos")]
mod volume_available_capacity_for_important_usage;
#[cfg(target_os = "macos")]
use volume_available_capacity_for_important_usage::*;
mod impl_storage_transaction_for_sqlite_storage;

// ─────────────────────────────────────────────────────────────────────
// StorageIntrospection — DB-layer health statistics.
// ─────────────────────────────────────────────────────────────────────

mod impl_storage_introspection_for_sqlite_storage;

// ─────────────────────────────────────────────────────────────────────
// At-rest encryption helpers: `encrypted_for_write`, `decrypted_for_read` and
// `assert_content_key_id_invariant`.
//
// The seam intercepts by (table, column) PAIR, never by column name alone.
// Which pairs those are, and the rule that decides whether a newly added table
// joins them, is stated once on `ROW_CRYPTO_PROTECTED_COLUMNS_BY_TABLE` in
// `sqlite/row_crypto_protected_columns_by_table.rs`.
// That declaration is the authority; do not restate the membership rule here.
//
// Mode 1 (Plaintext) is a complete no-op: neither encrypt nor decrypt
// is called and the values map passes through unchanged. So is any
// table absent from the protected map.
//
// Nonce discipline: production encryptions use a fresh OsRng nonce per
// call (via AesGcmAeadProvider). Tests that need a deterministic nonce
// inject one via AesGcmAeadProvider::encrypt_with_nonce (#[cfg(test)]).
// Never make production encryption deterministic — nonce reuse breaks
// AES-GCM confidentiality and authenticity.
// ─────────────────────────────────────────────────────────────────────

mod key_id_col;
pub(crate) use key_id_col::KEY_ID_COL;
mod row_crypto_protected_columns_by_table;
pub(crate) use row_crypto_protected_columns_by_table::ROW_CRYPTO_PROTECTED_COLUMNS_BY_TABLE;
mod protected_cols_for_table;
pub(crate) use protected_cols_for_table::protected_cols_for_table;
mod projection_needs_key_id;
pub(crate) use projection_needs_key_id::projection_needs_key_id;
mod refuse_protected_group_column;
pub(crate) use refuse_protected_group_column::refuse_protected_group_column;
mod encrypted_for_write;
pub(crate) use encrypted_for_write::encrypted_for_write;
mod decrypted_for_read;
pub(crate) use decrypted_for_read::decrypted_for_read;
mod assert_content_key_id_invariant;
pub(crate) use assert_content_key_id_invariant::assert_content_key_id_invariant;

// ─────────────────────────────────────────────────────────────────────
// RowStore.
// ─────────────────────────────────────────────────────────────────────

mod sqlite_row_store;
use sqlite_row_store::*;
mod sqlite_has_row_id_column;
use sqlite_has_row_id_column::*;
mod fetch_matching_keys;
use fetch_matching_keys::*;
mod fetch_row_by_conflict_columns;
use fetch_row_by_conflict_columns::*;
mod fetch_matching_rows_with_values;
use fetch_matching_rows_with_values::*;
mod sqlite_raw_row_key;
use sqlite_raw_row_key::*;
mod sqlite_update_pairing_exclusions;
use sqlite_update_pairing_exclusions::*;
mod sqlite_returned_update_row;
use sqlite_returned_update_row::*;
mod sqlite_update_returned_rows;
use sqlite_update_returned_rows::*;
mod sqlite_update_change;
use sqlite_update_change::*;
mod sqlite_update_unobserved;
use sqlite_update_unobserved::*;
mod decoded_row_id;
use decoded_row_id::*;
mod extract_row_key;
use extract_row_key::*;
mod table_column_type;
use table_column_type::*;
mod impl_row_store_for_sqlite_row_store;
mod count_grouped_rows;
use count_grouped_rows::count_grouped_rows;
mod scan_skip_corrupt_rows;
use scan_skip_corrupt_rows::scan_skip_corrupt_rows;

// ─────────────────────────────────────────────────────────────────────
// BlobStore.
// ─────────────────────────────────────────────────────────────────────

mod sqlite_blob_store;
use sqlite_blob_store::*;
mod impl_blob_store_for_sqlite_blob_store;

// ─────────────────────────────────────────────────────────────────────
// AuditLog.
// ─────────────────────────────────────────────────────────────────────

mod sqlite_audit_log;
use sqlite_audit_log::*;
mod audit_binds;
use audit_binds::*;
mod audit_cols;
use audit_cols::*;
mod decode_audit;
use decode_audit::*;
mod impl_audit_log_for_sqlite_audit_log;

// ─────────────────────────────────────────────────────────────────────
// StorageObserver.
// ─────────────────────────────────────────────────────────────────────

mod sqlite_observer;
use sqlite_observer::*;
mod impl_storage_observer_for_sqlite_observer;

// ─────────────────────────────────────────────────────────────────────
// DatasetStore SQLite conformance — SqliteDatasetStoreShim
//
// Holds the same Arc<Mutex<Inner>> as every other SQLite sub-store so
// dataset DDL and row ops run on the same serialized connection.
// Implements crate::dataset_store::DatasetStore by reusing `to_sql`,
// `read_value`, `compile_predicate`, `native_type` etc. from this module.
//
// No explicit COLLATE clause is added to TEXT columns in CREATE TABLE DDL:
// SQLite's BINARY collation (the default) is kept so byte order matches the
// InMemory backend.
// ─────────────────────────────────────────────────────────────────────

use crate::dataset_store::{
    ColumnStats, DatasetIndexDeclaration, DatasetSchema, DatasetStore, dataset_sort_cmp,
    dataset_index_name, dataset_native_type, dataset_table_name,
};

mod sqlite_dataset_store_shim;
pub use sqlite_dataset_store_shim::SqliteDatasetStoreShim;
mod impl_dataset_store_for_sqlite_dataset_store_shim;

// ── Dataset SQLite helpers (used by the DatasetStore impl) ───────────────────────────────

mod dataset_pk_column_for_table;
use dataset_pk_column_for_table::*;
mod dataset_declared_columns;
use dataset_declared_columns::*;
mod validate_dataset_text_predicate;
use validate_dataset_text_predicate::*;
mod dataset_insert_row;
use dataset_insert_row::*;
mod dataset_read_aggregate;
use dataset_read_aggregate::*;

// ─────────────────────────────────────────────────────────────────
// HLC round-trip tests
//
// These tests verify that an HLC stored to a .hlc column reads back
// with bit-identical field values.
//
// Known-answer: physical_time=0x0102030405, logical_count=0x0607, node_id=0x08
// Canonical packed (node<<56 | logical<<40 | phys):
//   = 0x08_0607_0102030405
// The known answer pins the canonical packing, so any layout change fails it.
// ─────────────────────────────────────────────────────────────────

#[cfg(test)]
mod hlc_roundtrip_tests;

// ─────────────────────────────────────────────────────────────────────
// extract_row_key schema-PK tests. `extract_row_key` (`sqlite/extract_row_key.rs`) reads the primary key
// from the schema declaration (`decl.primary_key[0]`), not a hardcoded "row_id"
// column, so a table whose primary key has another name gets its declared key.
// These tests pin that behaviour.
// ─────────────────────────────────────────────────────────────────────

#[cfg(test)]
mod extract_row_key_schema_pk_tests;

// ─────────────────────────────────────────────────────────────────────
// Fingerprint and Array round-trip tests .
//
// Verifies:
//   Fingerprint256 values write as a 32-byte BLOB (not NULL)
//             and decode back to TypedValue::Fingerprint on a declared
//             fingerprint column — proving no-NULL-write and round-trip.
//   A known-value Fingerprint256 survives insert → query
//             byte-identical.
//   TypedValue::Array writes as a JSON BLOB (not NULL).
// ─────────────────────────────────────────────────────────────────────

#[cfg(test)]
mod fingerprint_roundtrip_tests;

#[cfg(test)]
mod query_projected_tests;

// ─────────────────────────────────────────────────────────────────────
// At-rest encryption integration tests
//
// Covers:
//   - Plaintext mode is a complete no-op.
//   - Row-encryption mode round-trips: insert encrypted, read plaintext.
//   - A reader without the key sees ciphertext at rest.
//   - Full-database mode behaves identically to row-encryption at this layer.
//   - Wrong-key decryption fails (AES-GCM authentication failure).
//   - Cross-port envelope: the same AES-GCM-256 algorithm with a fixed
//     nonce produces the same ciphertext as the other port's provider.
//     (Verified via the NIST "feffe9" known-answer fixture already tested
//     in encryption_tests/aes_gcm_aead_provider.rs; the storage wiring test here proves the
//     envelope layout [nonce][tag][ciphertext] is consumed correctly.)
//
// Nonce-randomness note: production encryptions use OsRng (non-deterministic
// — nonce reuse breaks GCM). Tests that need a known ciphertext use
// AesGcmAeadProvider::encrypt_with_nonce (fixed-nonce seam, test-only).
// ─────────────────────────────────────────────────────────────────────

#[cfg(test)]
mod at_rest_encryption_tests;

// ─────────────────────────────────────────────────────────────────────
// Timestamp clamp and skip-corrupt tests
//
// Verifies three properties:
//   1. format_iso8601() clamps out-of-range epoch values to the RFC-3339 boundary
//      rather than writing a +NNNNN-... string that parse_iso8601 cannot read.
//   2. query_skip_corrupt skips rows with corrupt timestamp columns and
//      returns the remaining clean rows.
//   3. query_projected_skip_corrupt does the same for the projected scan path.
// ─────────────────────────────────────────────────────────────────────

#[cfg(test)]
mod timestamp_clamp_and_skip_corrupt_tests;
#[cfg(test)]
mod skipped_cell_tests;

// ─────────────────────────────────────────────────────────────────────
// SQL-identifier injection regression tests
//
// Every write path (insert, upsert, update) and the projected-read path
// must reject column names that could escape double-quote delimiters and
// alter the SQL string. Valid identifiers must continue to work so the
// guard does not regress normal writes.
// ─────────────────────────────────────────────────────────────────────

#[cfg(test)]
mod sql_identifier_injection_tests;

// ─────────────────────────────────────────────────────────────────────
// SQLite DB file symlink refusal and private-mode tests
//
// A symlink pre-planted at the estate DB path must be refused before
// `sqlite_open_v2` is called. A new DB file must be created with
// owner-only permissions (0600) on Unix. These tests use the filesystem
// so they require a real temp directory, not ":memory:".
// ─────────────────────────────────────────────────────────────────────

#[cfg(all(test, unix))]
mod sqlite_db_file_security_tests;

// ─────────────────────────────────────────────────────────────────
// A failed COMMIT closes the bracket
//
// The foreign-write gate treats a released bracket owner as "no bracket
// open". A COMMIT that fails must therefore leave the connection outside any
// transaction before ownership is released; otherwise the next write from
// another thread runs inside the orphaned SQL transaction. A deferred
// foreign-key violation is the portable way to make SQLite refuse a COMMIT
// while keeping the transaction open.
// ─────────────────────────────────────────────────────────────────

#[cfg(test)]
mod failed_commit_tests;

#[cfg(test)]
mod text_pk_row_key_tests;

#[cfg(test)]
mod sqlite_update_observed_receivers_tests;

#[cfg(test)]
mod literal_predicate_tests;

#[cfg(test)]
mod key_form_tests;

#[cfg(test)]
mod s50_rollback_declarations;

mod create_current_storage_layout;
use create_current_storage_layout::*;
mod sqlite_layout_write;
mod declared_table_exists;
use declared_table_exists::declared_table_exists;

mod sqlite_tables;
use sqlite_tables::*;
mod sqlite_indices;
use sqlite_indices::*;
mod sqlite_schema_write;
pub(crate) mod migration_exports {
    pub use super::declared_table_exists::declared_table_exists as sqlite_declared_table_exists;
    pub use super::sqlite_tables::sqlite_tables;
    pub use super::sqlite_indices::sqlite_indices;
    pub use super::sqlite_schema_write::*;
    pub use super::apply_migration_operation::apply_migration_operation;
    pub use super::record_ledger_version::record_ledger_version;
    pub use super::sqlite_ledger_row_version::sqlite_ledger_row_version;
    pub use super::audit_table::AUDIT_TABLE as SQLITE_AUDIT_TABLE;
    pub use super::audit_index::AUDIT_INDEX as SQLITE_AUDIT_INDEX;
    pub use super::audit_chrono_index::AUDIT_CHRONO_INDEX as SQLITE_AUDIT_CHRONO_INDEX;
    pub use super::main_base_table_exists::main_base_table_exists;
    pub use super::map_sql_err::map_sql_err;
    pub use super::sqlite_layout_write::sqlite_layout_write;
    pub use super::refuse_non_persistence_kit_store::refuse_non_persistence_kit_store as refuse_non_persistence_kit_sqlite_store;
    pub use super::storage_layout_version::storage_layout_version as sqlite_storage_layout_version;
    pub use super::stamp_storage_layout::stamp_storage_layout as stamp_sqlite_storage_layout;
    pub use super::storage_tables_ddl::{BLOB_TABLE as SQLITE_BLOB_TABLE, MIGRATIONS_TABLE};
}
