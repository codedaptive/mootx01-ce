//! PostgreSQL backend over the synchronous `postgres` crate (matching the sync
//! Storage trait). A fixed-size lazy connection pool holds the storage's
//! connections to its one database, which is one estate (SPEC I-9a). Schema
//! DDL, predicate compilation, and the value codec follow PERSISTENCEKIT_SPEC.
//! An HLC column holds `HLC::packed()` and reads back through `HLC::from_packed`.
//!
//! Live tests: this backend's live tests, conformance included, run when
//! `PERSISTENCEKIT_PG_URL` names a PostgreSQL server (`make pg-up` exports
//! it). Without one, each live test records a skip, or fails when
//! `POSTGRES_TEST_REQUIRED` is exactly "1" (`pg_test_support::pg_base_url`,
//! re-exported by `tests/common/mod.rs`). Implements RowStore, BlobStore, AuditLog,
//! StorageObserver + schema/generated-STORED-columns/append-only. The
//! backend owns no vector-search engine; it accommodates vector workloads'
//! storage needs through RowStore/BlobStore.
//!
//! Over 150 lines: the module root holds the two schema-name constants, the imports its children
//! share, the `mod` and `use` lines of every child under `postgres/`, and the
//! test-module declarations.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering as AtomicOrdering};
use std::sync::{Arc, Condvar, Mutex, MutexGuard};
use std::time::Duration;

use chrono::{DateTime, Utc};
use postgres::error::SqlState;
use postgres::types::ToSql;
use postgres::{Client, NoTls};
use postgres::fallible_iterator::FallibleIterator;
use postgres_native_tls::MakeTlsConnector;
use native_tls::TlsConnector as NativeTlsConnector;
use crate::postgres_tls::{effective_sslmode, PostgresTlsMode};
use crate::timestamp::{clamp_round_trip_ms, format_iso8601, MAX_ROUND_TRIP_MS, MIN_ROUND_TRIP_MS};
use substrate_types::hlc::HLC;
use uuid::Uuid;

/// The one schema that holds an estate's tables on PostgreSQL.
///
/// On PostgreSQL one database is one estate, as on SQLite one file is one
/// estate (SPEC I-9a): the connection string names the estate. Every open
/// of a database pins its connections to this schema, so every open reaches
/// the same data whatever estate ID the caller minted. The name carries no
/// estate ID on purpose; the estate ID is not read by this backend.
pub const ESTATE_SCHEMA_NAME: &str = "moot";

mod is_estate_id_schema_name;
use is_estate_id_schema_name::is_estate_id_schema_name;
mod postgres_layout_write;
mod declared_table_exists;
use declared_table_exists::declared_table_exists;
mod archive_schema_name;
pub use archive_schema_name::ARCHIVE_SCHEMA_NAME;
mod archive_manifest_table_name;
pub use archive_manifest_table_name::ARCHIVE_MANIFEST_TABLE_NAME;
pub(crate) mod statement_recorder;
use statement_recorder::note_statement;
mod postgres_layout_version;
mod postgres_tables;
use postgres_tables::*;
mod postgres_indices;
use postgres_indices::*;
mod postgres_schema_write;
mod audit_packed_layout_probe;
pub(crate) mod migration_exports {
    pub use super::declared_table_exists::declared_table_exists as postgres_declared_table_exists;
    pub use super::audit_packed_layout_probe::AUDIT_PACKED_LAYOUT_PROBE;
    pub use super::postgres_tables::postgres_tables;
    pub use super::postgres_indices::postgres_indices;
    pub use super::postgres_schema_write::*;
    pub use super::migration_operation_sql::migration_operation_sql;
    pub use super::error_map::pg_err_text;
    pub use super::is_estate_id_schema_name::is_estate_id_schema_name;
    pub use super::meta_version::meta_row_version;
    pub use super::record_kit_version::record_kit_version;
    pub use super::postgres_layout_write::postgres_layout_write;
    pub use super::refuse_non_persistence_kit_store::refuse_non_persistence_kit_store as refuse_non_persistence_kit_postgres_store;
    pub use super::ensure_reject_mutation_fn::ensure_reject_mutation_fn;
    pub use super::meta_version::read_meta_version_if_present;
    pub use super::storage_tables_ddl::BLOB_TABLE;
    pub use super::postgres_layout_version::postgres_layout_version;
    pub use super::audit_chrono_index::AUDIT_CHRONO_INDEX;
    pub use super::audit_index::AUDIT_INDEX;
    pub use super::audit_table::AUDIT_TABLE;
    pub use super::meta_table::META_TABLE;
}


/// The base-table catalog probe (`table_exists`, `audit_table_exists`, the
/// ledger read).
mod base_table_exists;
use base_table_exists::base_table_exists;

/// Server-free SQL checks for text range predicates on RowStore declarations.
#[cfg(test)]
mod text_range_collate_tests;

#[cfg(test)]
mod index_collation_tests;

use crate::{
    AesGcmAeadProvider, AuditEvent, AuditLog, BackendConfiguration, BlobChange, BlobEvent, BlobStore, CachingRowStore,
    ChangeOrigin, ColumnType, EstateConfiguration, EstateEncryptionConfig, IndexDeclaration,
    IsolationLevel, OrderClause, OrderDirection, RowHandle, RowKey, RowStore, SchemaDeclaration,
    SchemaKitRenameOutcome, SchemaLedgerVersion, Storage, StorageError, StorageEvent,
    StorageObserver,
    StoragePredicate, StorageResult, StorageRow, StorageTransaction, TableChange,
    TableDeclaration, TypedValue,
};
use crate::error::validate_sql_identifier;
use crate::postgres_redaction::PostgresSecretForms;
use crate::schema::{check_projected_read, validate_kit_id};
use crate::sql_quoting::quote_identifier;
use crate::predicate::{like_fold, like_tokens, LikeToken};
use crate::inventory_snapshot::{
    inventory_snapshot_columns, InventorySnapshot, InventorySnapshotBuilder, InventorySnapshotError, InventorySnapshotLimits,
    InventorySnapshotResult, INVENTORY_SNAPSHOT_DRAWERS_TABLE, INVENTORY_SNAPSHOT_NODES_TABLE,
};
// Mode 2 (RowEncryption) content seam — shared with the SQLite backend so the
// client-side AES-GCM-256 envelope is byte-identical across backends. Postgres
// has no whole-file analogue (the server owns the schema), so per-row content
// encryption is how the bytes are ciphertext at rest in the database. No-op for
// Plaintext / FullDatabase (see EstateEncryptionConfig::uses_row_crypto).
use crate::sqlite::{
    assert_content_key_id_invariant, decrypted_for_read, encrypted_for_write,
    projection_needs_key_id, protected_cols_for_table, refuse_protected_group_column, KEY_ID_COL,
};

// The value codec, cell decoding, error mapping, DDL and migration SQL, predicate
// compilation, the observer registry, the connection pool, the storage struct, the
// schema ledger, the SELECT builders and schema application: one topic per child
// file under `postgres/`.
mod pg_param;
mod json_array_text;
mod column_type_sql;
mod json_text;
mod pg_timestamp_micros;
mod is_timestamp_out_of_range_text;
use is_timestamp_out_of_range_text::is_timestamp_out_of_range_text;
mod read_value;
mod error_map;
mod server_error_text;
mod storage_tables_ddl;
mod meta_table;
use meta_table::META_TABLE;
mod audit_table;
use audit_table::AUDIT_TABLE;
mod audit_index;
use audit_index::AUDIT_INDEX;
mod audit_chrono_index;
use audit_chrono_index::AUDIT_CHRONO_INDEX;
mod create_table_sql;
mod migration_operation_sql;
mod postgres_like_pattern;
mod compile_predicate;
mod observer_registry;
mod pool;
mod pool_open_connection;
mod pool_checkout;
mod pool_connect;
mod pooled_client;
mod postgres_storage;
mod postgres_storage_impl;
mod postgres_storage_test_seams;
mod shared_skip_summary_sink;
use shared_skip_summary_sink::SharedSkipSummarySink;
mod meta_version;
mod record_kit_version;
use record_kit_version::record_kit_version;
mod merge_declarations;
mod projected_select;
mod pg_bind_value;
mod select_sql;
mod decode_rows;
mod skipped_cell;
use skipped_cell::skipped_cell;
mod apply_schema;
mod has_no_tables;
use has_no_tables::*;
mod database_has_user_tables;
use database_has_user_tables::*;
mod estate_base_table_exists;
use estate_base_table_exists::*;
mod refuse_non_persistence_kit_store;
use refuse_non_persistence_kit_store::*;
mod refuse_old_storage_layout;
use refuse_old_storage_layout::*;
mod open_existing_schema;
use open_existing_schema::open_existing_schema;
mod require_current_storage_layout;
use require_current_storage_layout::*;
mod ensure_reject_mutation_fn;
use ensure_reject_mutation_fn::*;
mod apply_schema_locked;
mod stamp_storage_layout;
use pg_param::*;
use json_array_text::*;
use column_type_sql::*;
use json_text::*;
use pg_timestamp_micros::*;
use read_value::*;
use error_map::*;
use server_error_text::*;
use storage_tables_ddl::*;
use create_table_sql::*;
use migration_operation_sql::*;
use postgres_like_pattern::*;
use compile_predicate::*;
use observer_registry::*;
use pool::*;
use pool_connect::*;
use pooled_client::*;
use postgres_storage::*;
use meta_version::*;
use merge_declarations::*;
use projected_select::*;
use pg_bind_value::*;
use select_sql::*;
use decode_rows::*;
use apply_schema::*;
use apply_schema_locked::*;
use stamp_storage_layout::*;
pub use postgres_storage::PostgresStorage;

// The Storage and StorageIntrospection impls, the transaction context and its
// sub-stores, the pool-checkout stores, the audit row codec, the observer and
// the dataset store: one topic per child file under `postgres/`.
mod postgres_storage_impl_storage;
mod capture_postgres_inventory_snapshot;
mod postgres_snapshot_rows;
mod postgres_storage_impl_introspection;
mod pg_change_buffer;
mod tx_conn;
mod tx_state;
mod pg_transaction_context;
mod tx_row_store;
mod tx_blob_store;
mod tx_audit_log;
mod pg_row_store;
mod pg_count_grouped;
use pg_count_grouped::pg_count_grouped;
mod pg_upsert_sql;
mod pg_returned_row_key;
mod pg_returned_update_changes;
mod pg_blob_store;
mod audit_codec;
mod pg_audit_log;
mod pg_observer;
mod pg_dataset_store;
mod pg_dataset_types;
mod recover_dataset_schema_from_pg;
mod pg_dataset_insert_row;
mod redacting_row_store;
mod redacting_blob_store;
mod redacting_audit_log;
mod redacting_dataset_store;
mod inventory_snapshot_error_redacted;
mod rename_postgres_schema_kit;
use redacting_row_store::RedactingRowStore;
use redacting_blob_store::RedactingBlobStore;
use redacting_audit_log::RedactingAuditLog;
use redacting_dataset_store::RedactingDatasetStore;
use inventory_snapshot_error_redacted::inventory_snapshot_error_redacted;
use rename_postgres_schema_kit::rename_postgres_schema_kit;
use capture_postgres_inventory_snapshot::*;
use postgres_snapshot_rows::*;
use pg_change_buffer::*;
use tx_conn::*;
use tx_state::*;
use pg_transaction_context::*;
use tx_row_store::*;
use tx_blob_store::*;
use tx_audit_log::*;
use pg_row_store::*;
use pg_upsert_sql::*;
use pg_returned_row_key::*;
use pg_returned_update_changes::*;
use pg_blob_store::*;
use audit_codec::*;
use pg_audit_log::*;
use pg_observer::*;
pub use pg_dataset_store::PgDatasetStore;
use pg_dataset_types::*;
use recover_dataset_schema_from_pg::*;
use pg_dataset_insert_row::*;

use crate::dataset_store::{
    ColumnStats as DatasetColumnStats, DatasetIndexDeclaration, DatasetSchema,
    DatasetStore, dataset_index_name, dataset_sort_cmp, dataset_table_name,
};
use crate::schema::ColumnDeclaration;

// The LIKE pattern translation, without a server.
#[cfg(test)]
mod like_pattern_tests;

// ─────────────────────────────────────────────────────────────────────
// Pool unit tests — no live server required.
// Construction, capacity, exhaustion timeout, and close semantics are
// all exercised with a connector that always fails (simulating "server
// unreachable"), letting the pool logic run in isolation. Live-path
// tests live in tests/postgres_conformance.rs and
// tests/postgres_storage_parity.rs (gate: PERSISTENCEKIT_PG_URL).
// ─────────────────────────────────────────────────────────────────────

#[cfg(test)]
mod pool_tests;

// ─────────────────────────────────────────────────────────────────────
// Transaction-context unit tests — no live server required.
//
// These tests verify that PgTransactionContext routes all sub-store
// calls through the single bracket connection (Arc<Mutex<PooledClient>>)
// rather than checking out additional pool connections. The structural
// guarantee is tested by constructing a PgTransactionContext with a
// known TxConn and asserting that every sub-store vended by the context
// holds a pointer-equal Arc — proving that no pool checkout occurs inside
// the block.
//
// Live transactional round-trip (BEGIN → DML → COMMIT in one PG
// transaction) is verified only when PERSISTENCEKIT_PG_URL is set: the
// conformance transaction group, which runs live from
// tests/postgres_conformance.rs (`run_all`).
// ─────────────────────────────────────────────────────────────────────

#[cfg(test)]
mod transaction_context_tests;

// ─────────────────────────────────────────────────────────────────────
// decode_audit / parse_audit_uuid unit tests — no live server required.
//
// parse_audit_uuid is the extracted helper that backs decode_audit. These
// tests verify the fail-loud contract: a corrupt UUID string returns
// CorruptStoredValue (not Uuid::nil()), a valid UUID round-trips correctly,
// and the column-name field in the error identifies the offending field.
//
// decode_audit itself requires a postgres::Row which cannot be constructed
// without a live server; end-to-end audit coverage for Postgres is the
// conformance audit group, which runs live from tests/postgres_conformance.rs
// (`run_all`, gated on PERSISTENCEKIT_PG_URL).
//
// current_schema_version parsing logic is also exercised here: the absence
// of a row must return 0 (fresh estate) while a row that fails i32 parsing
// must return CorruptStoredValue.
// ─────────────────────────────────────────────────────────────────────

#[cfg(test)]
mod decode_audit_tests;

// ── pg_type_to_column_type inverse-mapping tests ─────────────────────────
//
// Pure-function tests for the information_schema data_type → ColumnType mapping.
// No PG server required. These verify the exact inverse of `pg_dataset_type_sql`
// and run unconditionally in `cargo test` (not skip-gated).
//
// Mapping limits tested:
// - "bigint" → Int  (covers Bitmap + Hlc at the wire level; acceptable for datasets)
// - "bytea"  → Blob (covers Fingerprint at the wire level)
// - COLLATE "C" is not surfaced in information_schema.data_type; not testable here.
#[cfg(test)]
mod pg_type_mapping_tests;

// ─────────────────────────────────────────────────────────────────────
// PERSISTENCEKIT_SPEC B-2c on PostgreSQL, without a server.
//
// A statement failure is injected at the transaction's connection lock (the
// test seam on TxState); the sub-stores hold a PooledClient with no live
// client, so any statement that did reach the connection would panic. The live case is
// `postgres_caught_duplicate_key_rolls_the_block_back` in
// tests/block_handle_atomicity_tests.rs, gated on PERSISTENCEKIT_PG_URL.
// ─────────────────────────────────────────────────────────────────────

#[cfg(test)]
mod transaction_ended_pg_tests;

// ─────────────────────────────────────────────────────────────────────
// The PostgreSQL timestamp writer and error mapping, tested without a server.
// The live cases are in tests/postgres_storage_parity.rs.
// ─────────────────────────────────────────────────────────────────────
#[cfg(test)]
mod writer_and_error_map_tests;

/// The fingerprint, array and JSON binds (PERSISTENCEKIT_SPEC B-21) against the
/// shared fixture Tests/Conformance/postgres_bind_values.tsv: the same bytes and the
/// same JSON text for every row. Each value goes
/// through `to_param` and the driver's `to_sql_checked`, the bytes the
/// statement sends; no server is needed.
#[cfg(test)]
mod bind_value_tests;

// ─────────────────────────────────────────────────────────────────────
// Declared migration operations: the SQL each one issues, against the shared
// fixture Tests/Conformance/postgres_migration_sql.tsv, which pins the statement
// text for each label. The live
// ladder runs in the conformance groups (tests/postgres_conformance.rs).
// ─────────────────────────────────────────────────────────────────────

#[cfg(test)]
mod migration_sql_tests;

#[cfg(test)]
mod estate_open_lock_tests;

#[cfg(test)]
mod archive_predicate_tests;

/// The TIMESTAMPTZ read's range check and refusal text (PERSISTENCEKIT_SPEC
/// I-3), without a server. The live cases are in
/// tests/postgres_timestamp_range.rs.
#[cfg(test)]
mod timestamp_range_tests;
#[cfg(test)]
mod skipped_cell_tests;

#[cfg(test)]
mod row_where_seam_tests;

/// Observer stream contract for the PostgreSQL backend (pk-observer-pg-parity).
/// Server-free: the storage is built over a URL that is never dialled.
#[cfg(test)]
mod observer_pg_parity_tests;

#[cfg(test)]
mod mode2_text_bind_tests;

#[cfg(test)]
mod redacting_stores_stand_in;
#[cfg(test)]
mod redacting_stores_tests;
