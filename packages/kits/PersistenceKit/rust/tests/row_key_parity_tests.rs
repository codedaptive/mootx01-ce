//! Row keys for rows whose table has no declared key column (S-55, extending S-45).
//!
//! A row written to a table with no declared key column (an undeclared table on
//! SQLite and PostgreSQL, or a table declared with `primaryKey: []` on all three
//! backends) whose `row_id` decodes under the B-11 rule carries one change key,
//! that `row_id`, on insert, upsert, update and delete. `RowHandle.key` from insert
//! is that same key. A `row_id` that does not decode keeps the S-45 rule.
//!
//! Each test in the modules below is one vector of the pk-row-key-parity contract. Each runs on
//! every backend available to the run: SQLite and InMemory always, and PostgreSQL
//! pooled only when PERSISTENCEKIT_PG_URL names a scratch server
//! (`common::pg_base_url` prints the skip note otherwise). The Swift twins carry
//! the same test names.
//!
//! A test whose name ends `_in_transaction` runs the same checks on the PostgreSQL
//! transaction write path alone (K-592). It is skipped without PERSISTENCEKIT_PG_URL,
//! as the pooled target is, and fails instead when POSTGRES_TEST_REQUIRED is "1"
//! (`common::pg_base_url`).
//!
//! Checks record failures rather than panicking, so one run reports every red
//! check on every backend. Each failure line names the backend, the table shape
//! and the `row_id` form.
//!
//! Test-time note: each PostgreSQL target creates one database
//! (common::TestDatabase), and every storage the target makes opens it under
//! table and index names of its own (`Names`). Each database dropped on the
//! shared scratch cluster costs a forced checkpoint, which is why a target's
//! storages share one. No check waits on a sleep. A change that must arrive is
//! waited for with a bounded `recv_timeout`.

mod support;
mod support_targets;
mod support_factories;
mod support_report;
mod support_table;
mod support_keyed;
mod support_inmemory_refusal;
mod share_one_key;
mod duplicate_row_id;
mod upsert_keys;
mod undecodable_insert;
mod no_row_id;

// ---------------------------------------------------------------------------
// Vectors added by pk-row-key-rules (K-557, K-589, K-590, K-591; S-71, S-76).
// Each runs on the pooled targets under its base name and on the PostgreSQL
// transaction target under its `_in_transaction` name.
// ---------------------------------------------------------------------------
mod update_key;
mod composite_key;
mod undecodable_update_delete;
mod upsert_without_row_id;
mod upsert_over_undecodable;
mod upsert_writing_undecodable;
mod upsert_changes_nothing;
mod upsert_identical;
