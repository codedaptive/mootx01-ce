// codechi:test zit
//! The SQLite dataset route checks identifiers before schema discovery.

use persistence_kit::error::StorageError;
use persistence_kit::Storage;

use super::support_discovery::*;

// ---------------------------------------------------------------------------
// Order on the SQLite dataset route: identifiers, then schema discovery
// ---------------------------------------------------------------------------

/// The SQLite dataset route checks identifiers (table, then each column) before
/// it discovers the table's columns (`PRAGMA table_info`), and discovers them
/// before the row SELECT.
///
/// A read of a healthy dataset cannot tell the two orders apart, so the read
/// goes to a dataset whose schema discovery fails (`dataset_with_broken_discovery`),
/// through a store opened after the swap, so its connection prepares discovery
/// against the current schema. A well-formed column reaches discovery and fails
/// with its `BackendError`, which shows discovery is live. A malformed column
/// must be `InvalidIdentifier`: were identifiers checked after discovery, it
/// would get the same `BackendError` instead.
#[test]
fn sqlite_dataset_identifiers_are_checked_before_schema_discovery() {
    let broken = dataset_with_broken_discovery();
    let id = broken.id;
    let storage = open_sqlite_store(broken.estate, &broken.path);
    let datasets = storage.dataset_store().expect("dataset store");
    let well_formed = datasets.query_rows(id, None, &[], None, None, Some(&["label".to_owned()]));
    let malformed = datasets.query_rows(id, None, &[], None, None, Some(&["bad-name".to_owned()]));

    assert!(
        matches!(&well_formed, Err(StorageError::BackendError { underlying })
            if underlying == "PRAGMA table_info: no such table: main.gone"),
        "a well-formed column must reach schema discovery and fail there: {well_formed:?}"
    );
    assert!(
        matches!(&malformed, Err(StorageError::InvalidIdentifier { name }) if name == "bad-name"),
        "a malformed column must be InvalidIdentifier before schema discovery runs: {malformed:?}"
    );
}

/// A schema-discovery failure on a dataset projected read is discovery's own `BackendError`.
///
/// The read goes through the store that created the dataset, whose connection
/// already holds the prepared `PRAGMA table_info` statement, so the failure
/// arises while stepping it rather than preparing it. Were that error dropped,
/// discovery would answer "no such dataset", the declaration check would be
/// skipped, and the failure would surface only at the row SELECT.
#[test]
fn sqlite_dataset_schema_discovery_failure_is_a_backend_error() {
    let broken = dataset_with_broken_discovery();
    let datasets = broken.original.dataset_store().expect("dataset store");
    let read = datasets.query_rows(broken.id, None, &[], None, None, Some(&["label".to_owned()]));
    assert!(
        matches!(&read, Err(StorageError::BackendError { underlying })
            if underlying.starts_with("PRAGMA table_info") && underlying.contains("no such table")),
        "schema discovery's failure must be returned from discovery, not swallowed: {read:?}"
    );
}
