//! `classify_import_file`'s read: a missing file is an error. What it does
//! with the bytes it reads is `classify_import_bytes`, unit-tested beside it.
//!
//! Integration group: it reads a path in a temporary directory.

use mootx01_cli::test_support::community::transfer::classify_import_file;
use std::collections::HashSet;

#[test]
fn missing_file_is_an_error() {
    let dir = tempfile::tempdir().unwrap();
    assert!(classify_import_file(&dir.path().join("missing"), &HashSet::new(), 0).is_err());
}
