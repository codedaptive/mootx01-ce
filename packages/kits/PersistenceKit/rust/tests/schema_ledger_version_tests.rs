//! `Storage::schema_ledger_version_for` and `Storage::current_schema_version_for`
//! on SQLite, PostgreSQL and InMemory, through the public `Storage` API
//! (S-195, gates G1-G13 of the pk-ledger-absent-s195 contract).
//!
//! `Absent` means exactly that the ledger base table does not exist: SQLite's
//! `_storagekit_migrations`, PostgreSQL's `_storagekit_meta`, or on InMemory no
//! `open` or `migrate` on the instance has passed identifier validation. A
//! present ledger with no row for the kit is `Version(0)`. Every other failure
//! is an error, never `Absent` and never 0. `current_schema_version_for` reads
//! through the same path: `Absent` is 0, `Version(n)` is n, and every error
//! propagates. A stored SQLite version is read as `i32`: `i32::MIN` and
//! `i32::MAX` are read exactly, and one past either bound is an error.
//!
//! The reads are read only, so the SQLite cases compare the database file's
//! bytes before and after them, and every case that reads `Absent` reads it
//! twice.
//!
//! PostgreSQL cases run only when PERSISTENCEKIT_PG_URL names a scratch server.
//! Without it each test returns at once and passes, as the other PostgreSQL
//! suites do, or fails when POSTGRES_TEST_REQUIRED is "1" (`common::pg_base_url`).
//!
//! Test-support seams: the SQLite catalog-failure case calls
//! `SqliteStorage::fail_next_catalog_read_for_test`, and the wrapper cases use
//! the test-support wrappers; both exist only under `feature = "test-support"`.

mod support;
mod support_assertions;
mod support_raw;

#[cfg(feature = "test-support")]
mod forwarding;
mod inmemory;
mod pg;
mod sqlite;
mod trait_default;
