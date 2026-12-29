//! `read_json`: an operation sidecar missing a field reads as absent.
//!
//! Integration group: it reads a sidecar it writes in a temporary directory.

use mootx01_cli::test_support::community::estate_lifecycle::read_json;
use mootx01_cli::test_support::community::estate_lifecycle::OPERATION_STATE_FILE;
use mootx01_cli::community::estate_lifecycle::PersistedOperationState;
use std::fs;

#[test]
fn operation_state_missing_a_field_reads_as_absent() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join(OPERATION_STATE_FILE);
    fs::write(&path, r#"{"kind":"migrating","operationID":"x"}"#).unwrap();
    assert_eq!(read_json::<PersistedOperationState>(&path), None);
}
