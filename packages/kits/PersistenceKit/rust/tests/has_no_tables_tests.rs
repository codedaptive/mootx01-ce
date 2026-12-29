//! `Storage::has_no_tables` on SQLite, PostgreSQL and InMemory, through the public
//! `Storage` API (S-243, S-252).
//!
//! The fact is a read of the whole database, not of a declaration or of the
//! ledger. It answers `true` when no table counted by the backend rules below exists
//! and `false` otherwise. A ledger table, an ordinary table, a dataset table or a
//! foreign table counts, whether or not a declaration names it and whether or not
//! it holds rows. A catalog or connection failure is an error, never `Ok(true)`.
//! The fact writes nothing: no ledger, audit or schema change.
//!
//! Each backend module mirrors its Swift suite (`Tests/PersistenceKit*Tests/HasNoTablesTests.swift`)
//! case for case. Test names are the snake_case of the Swift names, so each pairs by name (R-14).
//! The shared default and wrapper cases are in `shared_cases`, outside the backend modules.
//!
//! Backend rules the cases exercise:
//! - SQLite: every `main.sqlite_master` row with `type = 'table'`, including the
//!   internal ledger and SQLite's own `sqlite_sequence`. Views and attached or
//!   temp catalogs do not count.
//! - PostgreSQL: relations of kind `r`, `p` and `f` in every non-system,
//!   non-temporary schema. Views, materialized views, sequences and indexes do
//!   not count, and neither does another session's temp table.
//! - InMemory: the ledger, each ordinary and dataset table, and the blob and audit
//!   tables once a successful write has materialized them. A write rolled back with
//!   its transaction takes its materialization with it. Reads, an absent delete,
//!   empty batches and a refused row write materialize nothing.
//!
//! Limits, stated rather than widened:
//! - SQLite temp and attached catalogs are not exercised: there is no test seam
//!   for creating them on the storage's own connection. Creating them on another
//!   connection would not exercise this probe's exclusions. The SQLite view case
//!   exercises only views, not temp or attached catalogs.
//! - SQLite indexes always belong to a table, so the table decides the answer and
//!   no table-free state isolates an index.
//! - PostgreSQL TOAST tables accompanying counted tables cannot be isolated in a
//!   table-free fixture; the probe excludes their TOAST namespaces.
//! - PostgreSQL foreign tables use a `NO HANDLER` wrapper. That needs a superuser
//!   role on the scratch server, and no extension is used.
//! - The PostgreSQL cases run only when `PERSISTENCEKIT_PG_URL` names a scratch
//!   server (`common::pg_base_url`). Without one they return early, or fail when
//!   `POSTGRES_TEST_REQUIRED` is "1", so they prove nothing on a machine without one.
//!
//! The SQLite catalog-failure case uses `SqliteStorage::fail_next_catalog_read_for_test`
//! and the wrapper case uses the test-support wrappers. Both are gated on
//! `test-support`, as the other seam suites are.

use crate::common::{ScratchDir, TestDatabase};
use crate::table_exists_tests::MinimalConformer;

use std::collections::BTreeMap;
#[cfg(feature = "test-support")]
use std::sync::Arc;

use persistence_kit::audit_log::AuditEvent;
use persistence_kit::dataset_store::DatasetSchema;
use persistence_kit::error::StorageError;
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::schema::{ColumnDeclaration, SchemaDeclaration, TableDeclaration};
use persistence_kit::sqlite::SqliteStorage;
use persistence_kit::storage::{
    BackendConfiguration, EstateConfiguration, IsolationLevel, SchemaLedgerVersion,
};
use persistence_kit::types::TypedValue;
#[cfg(feature = "test-support")]
use persistence_kit::test_support::{BlockHandleOnlyStorage, FaultCell, FaultingStorage};
use persistence_kit::{EstateCacheConfig, PostgresStorage, Storage};
use substrate_types::hlc::HLC;
use uuid::Uuid;

mod support;
mod shared_cases;
mod sqlite_cases;
mod postgres_cases;
mod inmemory_cases;

use support::*;
