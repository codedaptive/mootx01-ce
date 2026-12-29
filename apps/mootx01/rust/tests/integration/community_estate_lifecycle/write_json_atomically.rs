//! `write_json_atomically`: the write replaces the file and leaves no
//! temporary file.
//!
//! Integration group: it writes and lists files in a temporary directory.

use mootx01_cli::test_support::community::estate_lifecycle::write_json_atomically;
use mootx01_cli::test_support::community::estate_lifecycle::METADATA_FILE;
use mootx01_cli::test_support::community::estate_lifecycle::read_json;
use mootx01_cli::community::estate_lifecycle::EstateMetadata;
use std::fs;

#[test]
fn atomic_write_replaces_the_file_and_leaves_no_temp() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join(METADATA_FILE);
    fs::write(&path, b"old").unwrap();
    let metadata = EstateMetadata {
        name: "Home".into(),
        schema_version: "1.1".into(),
        receipt_id: "30000000-0000-0000-0000-000000000001".into(),
    };
    write_json_atomically(&path, &metadata);
    assert_eq!(read_json::<EstateMetadata>(&path), Some(metadata));
    assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 1);
}
