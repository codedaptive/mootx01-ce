//! `run_all`: drives every backend-universal conformance group in order.

use super::blob_audit::{audit_fixtures, blob_fixtures};
use super::generated_append_only::{append_only_fixtures, generated_column_fixtures};
use super::like::like_fixtures;
use super::no_key::no_key_column_update_and_delete_fixtures;
use super::rows_predicates::{predicate_fixtures, row_fixtures};
use super::schema_open::{
    fresh_open_add_column_idempotent_fixtures, fresh_open_drop_column_idempotent_fixtures,
    multi_kit_read_fixtures, schema_fixtures,
};
use super::support::Factory;
use super::transaction::transaction_fixtures;

/// Run every conformance group against a backend. Panics (fails
/// the test) on the first mismatch, tagging the backend name.
pub fn run_all(backend: &str, factory: &Factory) {
    schema_fixtures(backend, factory);
    fresh_open_add_column_idempotent_fixtures(backend, factory);
    fresh_open_drop_column_idempotent_fixtures(backend, factory);
    multi_kit_read_fixtures(backend, factory);
    row_fixtures(backend, factory);
    predicate_fixtures(backend, factory);
    like_fixtures(backend, factory);
    blob_fixtures(backend, factory);
    audit_fixtures(backend, factory);
    generated_column_fixtures(backend, factory);
    append_only_fixtures(backend, factory);
    transaction_fixtures(backend, factory);
    let supports_undeclared_tables = backend != "InMemory";
    no_key_column_update_and_delete_fixtures(backend, factory, supports_undeclared_tables);
}
