//! DatasetStore trait — typed row I/O for user-defined dataset tables.
//!
//! Byte-identical semantics with the Swift `PersistenceKit.DatasetStore` protocol.
//! Table naming, identifier validation, PK pre-sort, BINARY collation, and
//! f64-only floats are all specified here.
//!
//! # Structure
//!
//! This module owns:
//! - The `DatasetStore` trait and associated public types.
//! - The module-level helpers (`dataset_table_name`, `dataset_index_name`).
//! - The `InMemoryDatasetStore` conformance (test double).
//!
//! The SQLite conformance (`SqliteDatasetStoreShim`) lives under `sqlite/`
//! (`sqlite/sqlite_dataset_store_shim.rs`, impl in
//! `sqlite/impl_dataset_store_for_sqlite_dataset_store_shim.rs`) because
//! it must share `SqliteStorage`'s `Arc<Mutex<Inner>>` connection. Putting it
//! there mirrors the layout for every other store (SqliteRowStore, SqliteBlobStore,
//! SqliteAuditLog all live under `sqlite/`). The InMemory conformance is here
//! because `InMemoryDatasetStore` owns its own `Arc<Mutex<_>>` and does not need
//! access to `inmemory`-module-private types.
//!
//! # Table naming
//!
//! Each dataset owns one backing table: `ds_<uuid-no-hyphens>` (lowercase). The
//! `ds_` prefix starts with a letter; the 32 hex digits are all alphanumeric — the
//! whole name passes `validate_sql_identifier`, and every SQL site still quotes it.
//!
//! # Column identifier validation
//!
//! User-supplied column names (from `moot_file_dataset` and CSV headers) become
//! SQL identifiers. Every name passes `validate_sql_identifier`
//! (`[A-Za-z_][A-Za-z0-9_]*`, in `error.rs`) before any DDL or
//! DML is built. Rejection fails the whole operation — no sanitize-and-continue.
//!
//! # BINARY collation discipline
//!
//! TEXT column DDL emits no COLLATE clause: SQLite's BINARY collation (the default)
//! is preserved. Conformance tests assert byte-order TEXT ordering with non-ASCII
//! fixture strings.
//!
//! # Float discipline (parity law)
//!
//! `column_stats` min/max for REAL columns return `TypedValue::Float(f64)`. SQLite
//! returns `ValueRef::Real(f64)` → `TypedValue::Float` via the value codec.
//! No f32 is introduced anywhere on this path; cross-leg JSON wire text is identical.
//!
//! # PK pre-sort
//!
//! `append_rows` pre-sorts ascending by the declared primary-key column before
//! bulk insert, so rowid assignment tracks key order. When no PK is declared
//! rows are inserted in call-site order.

mod column_stats;
mod dataset_index_declaration;
mod dataset_index_name;
mod dataset_native_type;
mod dataset_schema;
mod dataset_sort_cmp;
mod dataset_table_name;
mod evaluate_predicate;
mod in_memory_dataset_store;
mod predicate_compare;

pub use column_stats::ColumnStats;
pub use dataset_index_declaration::DatasetIndexDeclaration;
pub use dataset_index_name::dataset_index_name;
pub(crate) use dataset_native_type::dataset_native_type;
pub use dataset_schema::DatasetSchema;
pub(crate) use dataset_sort_cmp::dataset_sort_cmp;
pub use dataset_table_name::dataset_table_name;
pub use in_memory_dataset_store::InMemoryDatasetStore;

use std::collections::BTreeMap;

use uuid::Uuid;

use crate::error::StorageResult;
use crate::predicate::{OrderClause, StoragePredicate};
use crate::types::{StorageRow, TypedValue};

/// Typed row I/O for user-defined dataset tables.
///
/// Sits alongside `RowStore` and `BlobStore` on the `Storage` trait.
/// Each dataset owns one backing table (`ds_<uuid-no-hyphens>`); the estate
/// handle lives in LocusKit. Column names are
/// user-supplied and always pass `validate_sql_identifier` —
/// rejection fails the whole operation with `StorageError::InvalidIdentifier`,
/// with no sanitize-and-continue path.
///
/// The API is synchronous, matching the Rust backend convention.
pub trait DatasetStore: Send + Sync {
    /// Create the backing table for dataset `id` from `schema` and declare
    /// `indexes`.
    ///
    /// - Idempotent: `CREATE TABLE IF NOT EXISTS` / no-op on existing table.
    /// - All column names are validated before any DDL; an invalid name returns
    ///   `Err(StorageError::InvalidIdentifier)`.
    fn create_dataset(
        &self,
        id: Uuid,
        schema: &DatasetSchema,
        indexes: &[DatasetIndexDeclaration],
    ) -> StorageResult<()>;

    /// Bulk-insert `rows` into the dataset backing table.
    ///
    /// - When `schema.primary_key_column` was declared, rows are pre-sorted
    ///   ascending by that column before insertion (rowid locality).
    /// - All rows land in one `BEGIN IMMEDIATE` transaction (GLK_BATCH1 seam).
    /// - Column names are validated before any DML.
    fn append_rows(
        &self,
        id: Uuid,
        rows: &[BTreeMap<String, TypedValue>],
    ) -> StorageResult<()>;

    /// Column-projecting predicate query over dataset rows.
    ///
    /// Delegates to the backend's existing predicate and projection machinery.
    /// `columns` is a projection list; `None` (or an empty list) returns all
    /// columns. Every name in a non-empty list must be a safe identifier and a
    /// column the dataset holds; a name it does not hold fails the read with
    /// `StorageError::UndeclaredColumn` (S-190) and no row is returned.
    /// TEXT ordering uses BINARY collation (byte order) — SQLite's default.
    fn query_rows(
        &self,
        id: Uuid,
        predicate: Option<&StoragePredicate>,
        order_by: &[OrderClause],
        limit: Option<usize>,
        offset: Option<usize>,
        columns: Option<&[String]>,
    ) -> StorageResult<Vec<StorageRow>>;

    /// Per-column aggregate statistics for the named column.
    ///
    /// Float min/max for REAL columns are `TypedValue::Float(f64)` — f64 only —
    /// guaranteeing identical JSON text across Swift and Rust legs.
    fn column_stats(&self, id: Uuid, column: &str) -> StorageResult<ColumnStats>;

    /// Drop the dataset's backing table.
    ///
    /// `DROP TABLE IF EXISTS` semantics — no-op if the table does not exist.
    fn drop_dataset(&self, id: Uuid) -> StorageResult<()>;
}

#[cfg(test)]
mod dataset_sort_order_tests;
