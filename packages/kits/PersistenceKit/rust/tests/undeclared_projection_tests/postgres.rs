// codechi:test zit
//! Projected reads on PostgreSQL refuse an undeclared column on every route.

use crate::common;
use common::TestDatabase;
use persistence_kit::{IsolationLevel, Storage};

use super::support::*;
use super::support_asserts::*;
use super::support_wrappers::*;
use super::support_dataset::*;

// ---------------------------------------------------------------------------
// PostgreSQL (contract C3, C5, C7): live; pooled PgRowStore, TxRowStore inside
// Storage::transaction
// ---------------------------------------------------------------------------

/// S1: the pooled strict read refuses the undeclared name; the physical column does not rescue it.
#[test]
fn postgres_strict_projection_refuses_an_undeclared_column() {
    let Some(db) = TestDatabase::from_env("postgres_strict_projection_refuses_an_undeclared_column") else {
        return;
    };
    let storage = postgres_estate(&db);
    strict_refused(storage.row_store().as_ref());
}

/// S2: the pooled strict read of declared columns returns today's rows.
#[test]
fn postgres_strict_projection_of_declared_columns_is_unchanged() {
    let Some(db) = TestDatabase::from_env("postgres_strict_projection_of_declared_columns_is_unchanged") else {
        return;
    };
    let storage = postgres_estate(&db);
    strict_declared(storage.row_store().as_ref());
}

/// S3: the pooled lenient read refuses the whole read rather than skipping.
#[test]
fn postgres_lenient_projection_refuses_an_undeclared_column_as_a_whole_read() {
    let Some(db) =
        TestDatabase::from_env("postgres_lenient_projection_refuses_an_undeclared_column_as_a_whole_read")
    else {
        return;
    };
    let storage = postgres_estate(&db);
    lenient_refused(storage.row_store().as_ref());
}

/// S4: the pooled lenient read of declared columns skips nothing.
// slow: live PostgreSQL test: it creates a database of its own on the test server, and each new connection incurs a SCRAM login on a SCRAM-configured server.
#[test]
fn postgres_lenient_projection_of_declared_columns_skips_nothing() {
    let Some(db) = TestDatabase::from_env("postgres_lenient_projection_of_declared_columns_skips_nothing")
    else {
        return;
    };
    let storage = postgres_estate(&db);
    lenient_declared(storage.row_store().as_ref());
}

/// S5: the strict read on the transaction's `TxRowStore` refuses the undeclared name.
// slow: live PostgreSQL test: it creates a database of its own on the test server, and each new connection incurs a SCRAM login on a SCRAM-configured server.
#[test]
fn postgres_strict_projection_in_a_transaction_refuses_an_undeclared_column() {
    let Some(db) =
        TestDatabase::from_env("postgres_strict_projection_in_a_transaction_refuses_an_undeclared_column")
    else {
        return;
    };
    let storage = postgres_estate(&db);
    in_transaction(&storage, IsolationLevel::ReadCommitted, strict_refused);
}

/// S6: the strict read of declared columns in a transaction returns today's rows.
#[test]
fn postgres_strict_projection_of_declared_columns_in_a_transaction_is_unchanged() {
    let Some(db) =
        TestDatabase::from_env("postgres_strict_projection_of_declared_columns_in_a_transaction_is_unchanged")
    else {
        return;
    };
    let storage = postgres_estate(&db);
    in_transaction(&storage, IsolationLevel::ReadCommitted, strict_declared);
}

/// S7: the lenient read in a transaction refuses the whole read.
// slow: live PostgreSQL test: it creates a database of its own on the test server, and each new connection incurs a SCRAM login on a SCRAM-configured server.
#[test]
fn postgres_lenient_projection_in_a_transaction_refuses_an_undeclared_column_as_a_whole_read() {
    let Some(db) = TestDatabase::from_env(
        "postgres_lenient_projection_in_a_transaction_refuses_an_undeclared_column_as_a_whole_read",
    ) else {
        return;
    };
    let storage = postgres_estate(&db);
    in_transaction(&storage, IsolationLevel::ReadCommitted, lenient_refused);
}

/// S8: the lenient read of declared columns in a transaction skips nothing.
// slow: live PostgreSQL test: it creates a database of its own on the test server, and each new connection incurs a SCRAM login on a SCRAM-configured server.
#[test]
fn postgres_lenient_projection_of_declared_columns_in_a_transaction_skips_nothing() {
    let Some(db) =
        TestDatabase::from_env("postgres_lenient_projection_of_declared_columns_in_a_transaction_skips_nothing")
    else {
        return;
    };
    let storage = postgres_estate(&db);
    in_transaction(&storage, IsolationLevel::ReadCommitted, lenient_declared);
}

/// S9: `CachingRowStore` forwards the refusal, strict and lenient.
// slow: live PostgreSQL test: it creates a database of its own on the test server, and each new connection incurs a SCRAM login on a SCRAM-configured server.
#[test]
fn postgres_projection_through_caching_row_store_refuses_an_undeclared_column() {
    let Some(db) =
        TestDatabase::from_env("postgres_projection_through_caching_row_store_refuses_an_undeclared_column")
    else {
        return;
    };
    let storage = postgres_estate(&db);
    both_refused(&caching_over(storage.row_store()));
}

/// S10: declared-only reads through `CachingRowStore` return today's rows, strict and lenient.
#[test]
fn postgres_projection_of_declared_columns_through_caching_row_store_is_unchanged() {
    let Some(db) =
        TestDatabase::from_env("postgres_projection_of_declared_columns_through_caching_row_store_is_unchanged")
    else {
        return;
    };
    let storage = postgres_estate(&db);
    both_declared(&caching_over(storage.row_store()));
}

/// S11: `HashingRowStore` forwards the refusal, strict and lenient.
#[test]
fn postgres_projection_through_hashing_row_store_refuses_an_undeclared_column() {
    let Some(db) =
        TestDatabase::from_env("postgres_projection_through_hashing_row_store_refuses_an_undeclared_column")
    else {
        return;
    };
    let storage = postgres_estate(&db);
    both_refused(&hashing_over(storage.row_store()));
}

/// S12: declared-only reads through `HashingRowStore` return today's rows, strict and lenient.
// slow: live PostgreSQL test: it creates a database of its own on the test server, and each new connection incurs a SCRAM login on a SCRAM-configured server.
#[test]
fn postgres_projection_of_declared_columns_through_hashing_row_store_is_unchanged() {
    let Some(db) =
        TestDatabase::from_env("postgres_projection_of_declared_columns_through_hashing_row_store_is_unchanged")
    else {
        return;
    };
    let storage = postgres_estate(&db);
    both_declared(&hashing_over(storage.row_store()));
}

/// S13: a dataset read naming an undeclared column is refused with the backing table.
#[test]
fn postgres_dataset_projection_refuses_an_undeclared_column() {
    let Some(db) = TestDatabase::from_env("postgres_dataset_projection_refuses_an_undeclared_column") else {
        return;
    };
    let storage = postgres_estate(&db);
    assert_dataset_refused(&storage);
}

/// S14: a dataset read of declared columns returns today's rows.
#[test]
fn postgres_dataset_projection_of_declared_columns_is_unchanged() {
    let Some(db) = TestDatabase::from_env("postgres_dataset_projection_of_declared_columns_is_unchanged")
    else {
        return;
    };
    let storage = postgres_estate(&db);
    assert_dataset_declared_only(&storage);
}

/// S15: a malformed column is `InvalidIdentifier` before the dataset is looked up.
#[test]
fn postgres_dataset_malformed_column_is_refused_before_the_dataset_lookup() {
    let Some(db) =
        TestDatabase::from_env("postgres_dataset_malformed_column_is_refused_before_the_dataset_lookup")
    else {
        return;
    };
    let storage = postgres_estate(&db);
    assert_malformed_column_refused_before_dataset_lookup(&storage);
}

/// A dataset with no columns refuses every projected name with its backing table.
// slow: live PostgreSQL test: it creates a database of its own on the test server, and each new connection incurs a SCRAM login on a SCRAM-configured server.
#[test]
fn postgres_dataset_with_no_columns_refuses_every_projected_name() {
    let Some(db) = TestDatabase::from_env("postgres_dataset_with_no_columns_refuses_every_projected_name")
    else {
        return;
    };
    let storage = postgres_estate(&db);
    assert_no_column_dataset_refuses_every_name(&storage);
}

/// A full read of a dataset with no columns (no list, and an empty list) is not refused.
#[test]
fn postgres_dataset_with_no_columns_full_read_is_not_refused() {
    let Some(db) = TestDatabase::from_env("postgres_dataset_with_no_columns_full_read_is_not_refused")
    else {
        return;
    };
    let storage = postgres_estate(&db);
    assert_no_column_dataset_full_read_is_not_refused(&storage);
}
