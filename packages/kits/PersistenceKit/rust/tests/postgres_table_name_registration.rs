//! Table-name registration refusal on PostgreSQL (R-85, contract section 4,
//! R-REG R1-R5), through the public `Storage` API.
//!
//! The refusals match the SQLite and InMemory cases in
//! `table_name_registration_tests/`. The refusal is decided before any SQL
//! runs, so no table is created, no schema-version stamp is written (on a
//! fresh database the version meta table itself does not exist afterwards),
//! and the error names the exact first failing table.
//!
//! Each case runs in a database of its own (`TestDatabase`), so the table
//! names here need no per-run suffix: no other case shares their schema.
//!
//! Runs only when PERSISTENCEKIT_PG_URL names a scratch server. Without it
//! each case returns at once and passes (or fails when POSTGRES_TEST_REQUIRED
//! is "1"), the same gate as `postgres_storage_parity.rs`; a live run is the only evidence these cases
//! ran, so run them through `make test-one`, which exports the URL.
//!
//! The C2 vectors (table-name-i21 step 2), in `postgres_table_name_registration/c2.rs`, extend the
//! refusal to column, index and migration-operation names: R1-R9 and the pass
//! vector, in the `postgres_refusals` module, with the test names of the
//! SQLite and InMemory vectors in `table_name_registration_tests/`.

mod support;
mod support_c2;

mod c2;
mod open;
