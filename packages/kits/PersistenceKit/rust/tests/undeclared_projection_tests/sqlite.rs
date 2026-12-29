// codechi:test zit
//! Projected reads on SQLite refuse an undeclared column on every route.

use crate::common::add_ghost_column::ADD_GHOST_COLUMN;
use crate::common::sqlite_estate::sqlite_estate;
use persistence_kit::{IsolationLevel, Storage};

use super::support_asserts::*;
use super::support_wrappers::*;
use super::support_dataset::*;

// ---------------------------------------------------------------------------
// SQLite (contract C3, C5)
// ---------------------------------------------------------------------------

/// S1: the pooled strict read refuses the undeclared name; the physical column does not rescue it.
#[test]
fn sqlite_strict_projection_refuses_an_undeclared_column() {
    strict_refused(sqlite_estate(ADD_GHOST_COLUMN).row_store().as_ref());
}

/// S2: the pooled strict read of declared columns returns today's rows.
#[test]
fn sqlite_strict_projection_of_declared_columns_is_unchanged() {
    strict_declared(sqlite_estate(ADD_GHOST_COLUMN).row_store().as_ref());
}

/// S3: the pooled lenient read refuses the whole read rather than skipping.
#[test]
fn sqlite_lenient_projection_refuses_an_undeclared_column_as_a_whole_read() {
    lenient_refused(sqlite_estate(ADD_GHOST_COLUMN).row_store().as_ref());
}

/// S4: the pooled lenient read of declared columns skips nothing.
#[test]
fn sqlite_lenient_projection_of_declared_columns_skips_nothing() {
    lenient_declared(sqlite_estate(ADD_GHOST_COLUMN).row_store().as_ref());
}

/// S5: the strict read on a transaction's row store refuses the undeclared name.
#[test]
fn sqlite_strict_projection_in_a_transaction_refuses_an_undeclared_column() {
    in_transaction(&*sqlite_estate(ADD_GHOST_COLUMN), IsolationLevel::Serializable, strict_refused);
}

/// S6: the strict read of declared columns in a transaction returns today's rows.
#[test]
fn sqlite_strict_projection_of_declared_columns_in_a_transaction_is_unchanged() {
    in_transaction(&*sqlite_estate(ADD_GHOST_COLUMN), IsolationLevel::Serializable, strict_declared);
}

/// S7: the lenient read in a transaction refuses the whole read.
#[test]
fn sqlite_lenient_projection_in_a_transaction_refuses_an_undeclared_column_as_a_whole_read() {
    in_transaction(&*sqlite_estate(ADD_GHOST_COLUMN), IsolationLevel::Serializable, lenient_refused);
}

/// S8: the lenient read of declared columns in a transaction skips nothing.
#[test]
fn sqlite_lenient_projection_of_declared_columns_in_a_transaction_skips_nothing() {
    in_transaction(&*sqlite_estate(ADD_GHOST_COLUMN), IsolationLevel::Serializable, lenient_declared);
}

/// S9: `CachingRowStore` forwards the refusal, strict and lenient.
#[test]
fn sqlite_projection_through_caching_row_store_refuses_an_undeclared_column() {
    both_refused(&caching_over(sqlite_estate(ADD_GHOST_COLUMN).row_store()));
}

/// S10: declared-only reads through `CachingRowStore` return today's rows, strict and lenient.
#[test]
fn sqlite_projection_of_declared_columns_through_caching_row_store_is_unchanged() {
    both_declared(&caching_over(sqlite_estate(ADD_GHOST_COLUMN).row_store()));
}

/// S11: `HashingRowStore` forwards the refusal, strict and lenient.
#[test]
fn sqlite_projection_through_hashing_row_store_refuses_an_undeclared_column() {
    both_refused(&hashing_over(sqlite_estate(ADD_GHOST_COLUMN).row_store()));
}

/// S12: declared-only reads through `HashingRowStore` return today's rows, strict and lenient.
#[test]
fn sqlite_projection_of_declared_columns_through_hashing_row_store_is_unchanged() {
    both_declared(&hashing_over(sqlite_estate(ADD_GHOST_COLUMN).row_store()));
}

/// S13: a dataset read naming an undeclared column is refused with the backing table.
#[test]
fn sqlite_dataset_projection_refuses_an_undeclared_column() {
    assert_dataset_refused(&*sqlite_estate(ADD_GHOST_COLUMN));
}

/// S14: a dataset read of declared columns returns today's rows.
#[test]
fn sqlite_dataset_projection_of_declared_columns_is_unchanged() {
    assert_dataset_declared_only(&*sqlite_estate(ADD_GHOST_COLUMN));
}

/// S15: a malformed column is `InvalidIdentifier` before the dataset is looked up.
#[test]
fn sqlite_dataset_malformed_column_is_refused_before_the_dataset_lookup() {
    assert_malformed_column_refused_before_dataset_lookup(&*sqlite_estate(ADD_GHOST_COLUMN));
}
