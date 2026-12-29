//! `lan_eligibility_counts`: the eligible and ineligible counts from the
//! capture ledger, and zero for an absent, corrupt or invalid ledger.
//!
//! Integration group: it reads the capture ledger it writes in a temporary directory.

use mootx01_cli::community::lan::lan_eligibility_counts;
use std::fs;

#[test]
fn policy_counts_from_ledger() {
    let dir = tempfile::tempdir().unwrap();
    fs::write(dir.path().join("capture-ledger.json"), r#"{
        "req-a":{"recordID":"rec-a","destinationID":"personal/capture","sensitivity":"normal","exportEligible":true,"lanEligible":true},
        "req-b":{"recordID":"rec-b","destinationID":"personal/capture","sensitivity":"elevated","exportEligible":true,"lanEligible":true},
        "req-c":{"recordID":"rec-c","destinationID":"personal/capture","sensitivity":"normal","exportEligible":true,"lanEligible":true},
        "req-d":{"recordID":"rec-d","destinationID":"personal/capture","sensitivity":"restricted","exportEligible":true,"lanEligible":true},
        "req-e":{"recordID":"rec-e","destinationID":"personal/capture","sensitivity":"normal","exportEligible":false,"lanEligible":true},
        "req-f":{"recordID":"rec-f","destinationID":"personal/capture","sensitivity":"normal","exportEligible":true,"lanEligible":false},
        "req-g":{"recordID":"rec-g","destinationID":"personal/capture","sensitivity":"secret","exportEligible":false,"lanEligible":false}
    }"#).unwrap();
    assert_eq!(lan_eligibility_counts(dir.path()), (3, 4));
}

#[test]
fn absent_ledger_counts_as_zero() {
    let dir = tempfile::tempdir().unwrap();
    assert_eq!(lan_eligibility_counts(dir.path()), (0, 0));
}

#[test]
fn corrupt_ledger_counts_as_zero() {
    let dir = tempfile::tempdir().unwrap();
    fs::write(dir.path().join("capture-ledger.json"), b"{not json").unwrap();
    assert_eq!(lan_eligibility_counts(dir.path()), (0, 0));
}

#[test]
fn invalid_entry_discards_all_counts() {
    let dir = tempfile::tempdir().unwrap();
    fs::write(dir.path().join("capture-ledger.json"), r#"{"req-a":{"recordID":"rec-a","destinationID":"personal/capture","sensitivity":"normal","exportEligible":true,"lanEligible":true},"req-b":{"recordID":"rec-b"}}"#).unwrap();
    assert_eq!(lan_eligibility_counts(dir.path()), (0, 0));
}
