//! `read_lan_ledger`: the decoded entries, and empty for an absent, corrupt,
//! invalid or non-object ledger.
//!
//! Integration group: it reads ledger files it writes in a temporary directory.

use mootx01_cli::community::lan::read_lan_ledger;
use std::fs;

#[test]
fn absent_file_reads_as_empty() {
    let dir = tempfile::tempdir().unwrap();
    assert!(read_lan_ledger(&dir.path().join("missing.json")).is_empty());
}

#[test]
fn corrupt_file_reads_as_empty() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("ledger.json");
    fs::write(&path, b"{not json").unwrap();
    assert!(read_lan_ledger(&path).is_empty());
}

#[test]
fn valid_file_decodes_entries_by_request_id() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("ledger.json");
    fs::write(&path, r#"{"req-a":{"recordID":"rec-a","destinationID":"personal/capture","sensitivity":"elevated","exportEligible":true,"lanEligible":false}}"#).unwrap();
    let ledger = read_lan_ledger(&path);
    assert_eq!(ledger.len(), 1);
    let entry = &ledger["req-a"];
    assert_eq!(entry.record_id, "rec-a");
    assert_eq!(entry.destination_id, "personal/capture");
    assert_eq!(entry.sensitivity, "elevated");
    assert!(entry.export_eligible);
    assert!(!entry.lan_eligible);
}

#[test]
fn one_invalid_entry_discards_the_whole_ledger() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("ledger.json");
    fs::write(&path, r#"{"req-a":{"recordID":"rec-a","destinationID":"personal/capture","sensitivity":"normal","exportEligible":true,"lanEligible":true},"req-b":{"recordID":"rec-b","destinationID":"personal/capture","sensitivity":"normal","exportEligible":true}}"#).unwrap();
    assert!(read_lan_ledger(&path).is_empty());
}

#[test]
fn non_object_ledger_reads_as_empty() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("ledger.json");
    fs::write(&path, b"[]").unwrap();
    assert!(read_lan_ledger(&path).is_empty());
}
