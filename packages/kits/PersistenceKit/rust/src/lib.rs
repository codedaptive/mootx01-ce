//! persistence-kit
//! Kept whole: its cfg(test) mod lines fix the unit test module paths, and it holds the crate's re-export list.
//!
//! Storage abstraction layer. Closed-enum predicate algebra, typed values, schema
//! declaration, Storage + RowStore + BlobStore + AuditLog +
//! StorageObserver traits. PersistenceKit owns no vector-search
//! engine — dense-embedding k-NN lives in SynapseKit; every
//! backend instead accommodates vector workloads' storage needs
//! through the general RowStore / BlobStore surfaces. InMemory,
//! SQLite, and PostgreSQL backends all ship. PostgreSQL
//! conformance requires `PERSISTENCEKIT_PG_URL` to point at a live server.
//!
//! Design notes:
//!   - TypedValue has the same cases as the Swift enum
//!   - StoragePredicate is closed; same operator families
//!   - Traits are synchronous (Result<T, StorageError>): the in-process backends
//!     do no real async I/O. A backend that needs async (e.g. tokio-postgres)
//!     can wrap its own runtime.

// Links the vendored SQLCipher engine. Nothing in this crate calls the
// `sqlcipher` crate, and rustc does not link a dependency that no code names, so
// without this line its OpenSSL libcrypto would be left off the link and every
// binary would fail with undefined ERR_* and EVP_* symbols from the codec.
extern crate sqlcipher;

pub mod audit_log;
pub mod blob_store;
pub mod bulk_write_options;
pub mod cache_config;
pub mod cache_invalidator;
pub mod caching_row_store;
pub mod database_inventory;
pub mod dataset_store;
pub mod encryption;
pub mod error;
pub mod estate_migration;
// gc_pin and snapshot_registry types accessed via module path (like replication).
pub mod gc_pin;
pub mod generated_column;
mod group_key;
pub mod hashing_row_store;
pub mod in_list;
pub mod inmemory;
pub mod introspection;
pub mod inventory_snapshot;
// Canonical schema layout signatures + deterministic table inventories
// (GLK shared-content 1.1, P0). Accessed via module path or the re-exports
// below.
pub mod layout_signature;
// Physical storage maintenance — WAL checkpoint + page reclamation
// (GLK shared-content 1.1, P5).
pub mod maintenance;
pub mod observer;
pub mod postgres;
pub mod postgres_redaction;
#[doc(hidden)]
pub mod schema_migrations_seam;
pub mod postgres_tls;
pub mod predicate;
pub mod incremental_replication;
pub mod replication;
// The process-wide resident index memory ledger (SPEC I-22a).
pub mod resident_memory_ledger;
mod row_group_count;
pub mod row_key_derivation;
pub mod row_store;
pub mod schema;
pub mod snapshot_registry;
// The one SQL string-literal and identifier quoter (SPEC I-21a); re-exported
// below.
pub mod sql_quoting;
pub(crate) mod skip_log;
pub(crate) mod skip_summary_sink;
pub(crate) mod default_skip_summary;
pub mod sqlite;
pub mod storage;
pub mod storage_layout;
// The public timestamp codec (SPEC I-3): ISO-8601 text <-> epoch milliseconds
// and the write clamp, used by both backends and by the kits above.
pub mod timestamp;
mod tx_coordinator;
mod estate_file_state_through;
mod main_file_head;
mod open_flags_without_create;
mod python_surface;
// Self-report telemetry via IntellectusLib.
// report_storage_stats wraps StorageIntrospection::stats and emits persistence.db.*
// metrics. Off by default — zero cost when monitoring is disabled.
pub mod telemetry;
// Storage fault decorators, storage test seams, and re-exports of
// EstateEncryption's SQLite initialization override. Enable `test-support` only
// in [dev-dependencies]; default builds omit these helpers, and the forwarded
// EstateEncryption feature rejects builds without debug assertions (S-84).
#[cfg(feature = "test-support")]
pub mod test_support;
// Shared live-PostgreSQL required/skip rule and the fresh-database guard
// (`TestDatabase`), without the SQLite initialization seam. Enable `pg-test-support` only in [dev-dependencies] (S-84).
#[cfg(feature = "pg-test-support")]
pub mod pg_test_support;
#[cfg(all(feature = "pg-test-support", not(debug_assertions)))]
compile_error!("pg-test-support is test-only and must only be enabled from [dev-dependencies]");
pub mod types;
pub mod wal_checkpoint_mode;
pub mod wal_checkpoint_result;
#[cfg(test)]
mod test_scratch;

pub use audit_log::*;
pub use blob_store::*;
pub use bulk_write_options::*;
pub use wal_checkpoint_mode::*;
pub use wal_checkpoint_result::*;
pub use cache_config::*;
pub use cache_invalidator::CacheInvalidator;
pub use caching_row_store::{CachingRowStore, ParentChainProvider};
pub use in_list::{
    delete_in_chunks, in_list_chunks, query_in_chunks, update_in_chunks, IN_LIST_CHUNK_SIZE,
};
pub use hashing_row_store::{HashingRowStore, HashOnWriteConfig, ContentHashProvider, HashParentChainProvider};
pub use encryption::{
    apply_install_encryption_to_conn_with_backup,
    attach_with_install_key, check_pre_encryption_orphan, create_install_key,
    ensure_install_key, install_key_path, install_key_path_occupied, load_install_key, remove_install_key, repair_install_key,
    restore_estate_install_key, sqlite_open_v2,
    AeadProvider, AesGcmAeadProvider, EncryptionMode, EstateEncryptionConfig,
    InstallKeyBackup, InstallKeyRepair, InstallKeyRestore, InstallKeySource, LoadedInstallKey, RowCrypto,
    INSTALL_KEY_FILE,
};
// Owner-only custody (files, and keys under HKEY_CURRENT_USER), re-exported
// from EstateEncryption so callers above PersistenceKit reach it without an
// estate-encryption dependency (R-34). The error type is re-exported on every
// target, so callers can name it off Windows too; the rest is Windows only.
pub use estate_encryption::OwnerOnlyTargetError;
#[cfg(windows)]
pub use estate_encryption::{
    create_new_owner_only, current_user_key_owned_by_current_user,
    restrict_current_user_key_to_owner, OwnerOnlyTarget,
};
pub use estate_encryption::is_escaped_scalar;
#[cfg(not(windows))]
pub use estate_encryption::platform_default_from_home;
pub use error::*;
pub use generated_column::*;
pub use group_key::GroupKey;
pub use row_group_count::RowGroupCount;
pub use introspection::{StorageIntrospection, StorageStats};
pub use inventory_snapshot::*;
pub use layout_signature::{layout_signature_digest, layout_signature_text};
pub use database_inventory::{capture_inventory, TableInventory};
pub use telemetry::report_storage_stats;
pub use observer::*;
pub use postgres::{PostgresStorage, ARCHIVE_MANIFEST_TABLE_NAME, ARCHIVE_SCHEMA_NAME, ESTATE_SCHEMA_NAME};
pub use postgres_redaction::redact_postgres_secrets;
pub use predicate::*;
pub use python_surface::run_python_surface;
pub use resident_memory_ledger::ResidentMemoryLedger;
// Replication types are not re-exported at crate root to avoid namespace collision.
// Import them as `use persistence_kit::replication::{replicate, flush, hydrate, ...}`.
pub use row_key_derivation::{
    composite_row_key, deterministic_row_key, id_spellings_from_text, integer_row_key,
    parse_uuid_text,
};
pub use row_store::*;
pub use schema::*;
pub use sql_quoting::{quote_identifier, quote_string_literal};
pub use sqlite::{
    SqliteEstateFileState, SqliteJournalFormat, SqliteShard,
    SqliteStorage,
};
// Test seam: the steps `SqliteStorage::with_open_step_hook` reports. Absent
// from builds without `cfg(test)` or the `test-support` feature.
#[cfg(any(test, feature = "test-support"))]
pub use sqlite::SqliteOpenStep;
pub use storage::*;
pub use storage_layout::{STORAGE_LAYOUT_KIT_ID, STORAGE_LAYOUT_VERSION};
pub use types::*;

#[cfg(test)]
mod cache_config_tests;
#[cfg(test)]
mod cache_wiring_tests;
#[cfg(test)]
mod cache_invalidator_backend_tests;
#[cfg(test)]
mod migrate_cache_eviction_tests;
#[cfg(test)]
mod caching_row_store_tests;
#[cfg(test)]
mod skip_corrupt_forward_tests;
#[cfg(test)]
mod skip_log_tests;
#[cfg(test)]
mod default_skip_summary_tests;
#[cfg(test)]
mod row_store_count_grouped_default_tests;
#[cfg(test)]
mod encryption_tests;
// The autocommit check and its test-only full-disk seam (PERSISTENCEKIT_SPEC
// B-2c). In-crate: the seam exists only under cfg(test) or `test-support`.
#[cfg(test)]
mod transaction_ended_tests;
// InMemory equality deletes: visit counts, result equivalence with the scan,
// key rewrites, rollback, and schema operations (in-crate: the counter is cfg(test)).
#[cfg(test)]
mod inmemory_key_index_tests;
// InMemory declared indexes: visit counts and scan equivalence for query,
// count, update, delete and the upsert conflict lookup on indexed columns,
// and the index kept exact across every mutation and schema operation.
#[cfg(test)]
mod inmemory_declared_index_tests;
