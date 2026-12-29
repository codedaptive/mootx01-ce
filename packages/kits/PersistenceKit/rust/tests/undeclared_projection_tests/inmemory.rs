// codechi:test zit
//! Projected reads on InMemory refuse an undeclared column on every route.

use persistence_kit::dataset_store::dataset_table_name;
use persistence_kit::error::StorageError;
use persistence_kit::{Column, IsolationLevel, Storage, StoragePredicate};

use super::support::*;
use super::support_asserts::*;
use super::support_wrappers::*;
use super::support_dataset::*;

// ---------------------------------------------------------------------------
// InMemory (contract C3, C5)
// ---------------------------------------------------------------------------

/// S1: the strict read refuses the undeclared name instead of omitting it.
#[test]
fn inmemory_strict_projection_refuses_an_undeclared_column() {
    strict_refused(inmemory_estate().row_store().as_ref());
}

/// S2: the strict read of declared columns returns today's rows.
#[test]
fn inmemory_strict_projection_of_declared_columns_is_unchanged() {
    strict_declared(inmemory_estate().row_store().as_ref());
}

/// S3: the lenient read refuses the whole read rather than skipping.
#[test]
fn inmemory_lenient_projection_refuses_an_undeclared_column_as_a_whole_read() {
    lenient_refused(inmemory_estate().row_store().as_ref());
}

/// S4: the lenient read of declared columns skips nothing.
#[test]
fn inmemory_lenient_projection_of_declared_columns_skips_nothing() {
    lenient_declared(inmemory_estate().row_store().as_ref());
}

/// S5: the strict read on a transaction's row store refuses the undeclared name.
#[test]
fn inmemory_strict_projection_in_a_transaction_refuses_an_undeclared_column() {
    in_transaction(&inmemory_estate(), IsolationLevel::ReadCommitted, strict_refused);
}

/// S6: the strict read of declared columns in a transaction returns today's rows.
#[test]
fn inmemory_strict_projection_of_declared_columns_in_a_transaction_is_unchanged() {
    in_transaction(&inmemory_estate(), IsolationLevel::ReadCommitted, strict_declared);
}

/// S7: the lenient read in a transaction refuses the whole read.
#[test]
fn inmemory_lenient_projection_in_a_transaction_refuses_an_undeclared_column_as_a_whole_read() {
    in_transaction(&inmemory_estate(), IsolationLevel::ReadCommitted, lenient_refused);
}

/// S8: the lenient read of declared columns in a transaction skips nothing.
#[test]
fn inmemory_lenient_projection_of_declared_columns_in_a_transaction_skips_nothing() {
    in_transaction(&inmemory_estate(), IsolationLevel::ReadCommitted, lenient_declared);
}

/// S9: `CachingRowStore` forwards the refusal, strict and lenient.
#[test]
fn inmemory_projection_through_caching_row_store_refuses_an_undeclared_column() {
    both_refused(&caching_over(inmemory_estate().row_store()));
}

/// S10: declared-only reads through `CachingRowStore` return today's rows, strict and lenient.
#[test]
fn inmemory_projection_of_declared_columns_through_caching_row_store_is_unchanged() {
    both_declared(&caching_over(inmemory_estate().row_store()));
}

/// S11: `HashingRowStore` forwards the refusal, strict and lenient.
#[test]
fn inmemory_projection_through_hashing_row_store_refuses_an_undeclared_column() {
    both_refused(&hashing_over(inmemory_estate().row_store()));
}

/// S12: declared-only reads through `HashingRowStore` return today's rows, strict and lenient.
#[test]
fn inmemory_projection_of_declared_columns_through_hashing_row_store_is_unchanged() {
    both_declared(&hashing_over(inmemory_estate().row_store()));
}

/// S13: a dataset read naming an undeclared column is refused with the backing table.
#[test]
fn inmemory_dataset_projection_refuses_an_undeclared_column() {
    assert_dataset_refused(&inmemory_estate());
}

/// S14: a dataset read of declared columns returns today's rows.
#[test]
fn inmemory_dataset_projection_of_declared_columns_is_unchanged() {
    assert_dataset_declared_only(&inmemory_estate());
}

/// S15: a malformed column is `InvalidIdentifier` before the dataset is looked up.
#[test]
fn inmemory_dataset_malformed_column_is_refused_before_the_dataset_lookup() {
    assert_malformed_column_refused_before_dataset_lookup(&inmemory_estate());
}

/// A dataset with no columns refuses every projected name with its backing table.
#[test]
fn inmemory_dataset_with_no_columns_refuses_every_projected_name() {
    assert_no_column_dataset_refuses_every_name(&inmemory_estate());
}

/// A full read of a dataset with no columns (no list, and an empty list) is not refused.
#[test]
fn inmemory_dataset_with_no_columns_full_read_is_not_refused() {
    assert_no_column_dataset_full_read_is_not_refused(&inmemory_estate());
}

/// A malformed projected name is `InvalidIdentifier`, strict and lenient, rather
/// than dropped from a read that returns rows.
#[test]
fn inmemory_projection_refuses_a_malformed_column_name() {
    let storage = inmemory_estate();
    let rows = storage.row_store();
    let columns = ["label", "bad-name"];
    let malformed = || StorageError::InvalidIdentifier { name: "bad-name".into() };
    assert_refused(rows.query_projected("items", &columns, None, &[], None, None), malformed());
    assert_refused(rows.query_projected_skip_corrupt("items", &columns, None, &[], None, None), malformed());
}

#[test]
fn in_memory_dataset_reads_check_the_projection_before_is_text() {
    let storage = inmemory_estate();
    let id = create_dataset(&storage);
    let datasets = storage.dataset_store().expect("dataset store");
    let predicate = StoragePredicate::IsText(Column::new("", "nope"));
    let columns = ["id".to_owned(), UNDECLARED.to_owned()];
    assert_refused(
        datasets.query_rows(id, Some(&predicate), &[], None, None, Some(&columns)),
        StorageError::UndeclaredColumn { table: dataset_table_name(id), column: "ghost".into() },
    );
}
