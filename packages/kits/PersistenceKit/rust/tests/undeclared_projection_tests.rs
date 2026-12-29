//! Undeclared projected columns are refused (S-190).
//!
//! A projected read (a non-empty column list) that names a column the table's
//! declaration does not declare fails the whole read with
//! `StorageError::UndeclaredColumn { table, column }` on every backend and dataset
//! route, strict and lenient alike. Row stores check identifiers and declarations
//! before issuing SQL. Dataset routes check identifiers before schema discovery
//! and declarations before the row SELECT; SQLite PRAGMA and PostgreSQL
//! information_schema discovery may precede declaration refusal. Nothing is
//! skipped or counted.
//!
//! Every test pairs by name with its Swift twin (R-14, R-260).
//!
//! - `v1_` to `v9b_`, `malformed_*_with_no_declaration`: the pure check,
//!   `validate_projected_columns`, on the shared vectors.
//! - `<backend>_` + one stem per route, for `sqlite`, `postgres` and `inmemory`:
//!   the strict and the lenient read, pooled and inside `Storage::transaction`,
//!   through `CachingRowStore` and `HashingRowStore`, and the dataset
//!   `query_rows`. Each `*_refuses_*` test has a declared-only twin
//!   (`*_is_unchanged`, `*_skips_nothing`) that returns the rows, keys and order
//!   a read returns today.
//! - `*_dataset_malformed_column_*`, `inmemory_projection_refuses_a_malformed_*`,
//!   `*_dataset_with_no_columns_*`: identifier refusals and the no-column dataset.
//! - `sqlite_projection_of_a_protected_column_*`: the store's own key metadata
//!   (`keyID`) is added after the check and is never refused.
//! - `sqlite_dataset_identifiers_are_checked_before_schema_discovery`: the order
//!   on the SQLite dataset route, observed on a dataset whose schema discovery
//!   fails (its table replaced by a view over a dropped table).
//! - `sqlite_dataset_schema_discovery_failure_is_a_backend_error`: on that
//!   dataset, a discovery failure is discovery's own `BackendError`, never
//!   swallowed into a skipped declaration check.
//!
//! The fixture is one table, `items`, with two declared columns, `id` and
//! `label`, and two rows. Where the physical table can hold the undeclared name
//! (SQLite and PostgreSQL) the name is added physically after the open, the way
//! a table that outlived its declaration would hold it; projected reads still
//! refuse the name. InMemory holds no physical columns, and a SQLite dataset's
//! catalog is its declaration, so there the name is simply undeclared.
//!
//! PostgreSQL cases need PERSISTENCEKIT_PG_URL. Under POSTGRES_TEST_REQUIRED=1 a
//! missing URL fails them; without the flag they print a skip line.

mod support;
mod support_asserts;
mod support_wrappers;
mod support_dataset;
mod support_discovery;
mod pure_check;
mod sqlite;
mod postgres;
mod inmemory;
mod discovery_order;
mod key_metadata;
