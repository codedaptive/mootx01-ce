//! `CommunityLanCoordinator`: its status, policy counts, start, stop and
//! eligibility refresh, and the shape of every answer.
//!
//! Integration group: the coordinator reads the capture ledger from a temporary layout directory.

use mootx01_cli::community::lan::CommunityLanCoordinator;
use mootx01_cli::test_support::community::lan::CommunityLanCoordinatorTestAccess;
use serde_json::json;
use std::fs;

#[test]
fn fresh_coordinator_is_stopped() {
    let dir = tempfile::tempdir().unwrap();
    let coordinator = CommunityLanCoordinator::new(dir.path().to_path_buf());
    assert_eq!(coordinator.status(), json!({"state":"stopped"}));
}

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
    let coordinator = CommunityLanCoordinator::new(dir.path().to_path_buf());
    assert_eq!(coordinator.policy(), json!({"eligibleCount":3,"ineligibleCount":4,"policyDescription":"Only explicitly LAN-eligible and export-eligible records below restricted sensitivity are served."}));
}

#[test]
fn restart_does_not_restore_serving() {
    let dir = tempfile::tempdir().unwrap();
    let first = CommunityLanCoordinator::new(dir.path().to_path_buf());
    first.start();
    first.stop();
    let second = CommunityLanCoordinator::new(dir.path().to_path_buf());
    assert_eq!(second.status(), json!({"state":"stopped"}));
}

#[test]
fn start_denied_without_authority() {
    let dir = tempfile::tempdir().unwrap();
    let coordinator = CommunityLanCoordinator::new(dir.path().to_path_buf());
    assert_eq!(coordinator.start(), json!({"outcome":"denied","reason":"lan-authority-missing"}));
}

#[test]
fn stop_answers_stopped() {
    let dir = tempfile::tempdir().unwrap();
    let coordinator = CommunityLanCoordinator::new(dir.path().to_path_buf());
    assert_eq!(coordinator.stop(), json!({"outcome":"stopped"}));
}

#[test]
fn contract_shape_validation() {
    let dir = tempfile::tempdir().unwrap();
    let coordinator = CommunityLanCoordinator::new(dir.path().to_path_buf());
    assert_eq!(coordinator.status(), json!({"state":"stopped"}));
    assert_eq!(coordinator.policy(), json!({
        "eligibleCount":0,"ineligibleCount":0,
        "policyDescription":"Only explicitly LAN-eligible and export-eligible records below restricted sensitivity are served."
    }));
    assert_eq!(coordinator.start(), json!({"outcome":"denied","reason":"lan-authority-missing"}));
    assert_eq!(coordinator.stop(), json!({"outcome":"stopped"}));
    assert_eq!(coordinator.refresh_eligibility(), json!({"outcome":"updated","eligibleCount":0,"ineligibleCount":0}));
}

#[test]
fn answers_are_bare_objects() {
    let dir = tempfile::tempdir().unwrap();
    let coordinator = CommunityLanCoordinator::new(dir.path().to_path_buf());
    for answer in [coordinator.status(), coordinator.policy(), coordinator.start(), coordinator.stop(), coordinator.refresh_eligibility()] {
        let object = answer.as_object().unwrap();
        assert!(!object.contains_key("structuredContent"), "{answer}");
        assert!(!object.contains_key("content"), "{answer}");
    }
}

#[test]
fn refresh_refused_when_forbidden() {
    let dir = tempfile::tempdir().unwrap();
    let coordinator = CommunityLanCoordinator::new(dir.path().to_path_buf());
    coordinator.enable_policy_forbids_refresh();
    assert_eq!(coordinator.refresh_eligibility(), json!({"outcome":"refused","reason":"lan-policy-forbidden"}));
}

#[test]
fn refresh_updated_reads_ledger_live() {
    let dir = tempfile::tempdir().unwrap();
    let ledger = dir.path().join("capture-ledger.json");
    fs::write(&ledger, r#"{"req-a":{"recordID":"rec-a","destinationID":"personal/capture","sensitivity":"normal","exportEligible":true,"lanEligible":true}}"#).unwrap();
    let coordinator = CommunityLanCoordinator::new(dir.path().to_path_buf());
    assert_eq!(coordinator.refresh_eligibility(), json!({"outcome":"updated","eligibleCount":1,"ineligibleCount":0}));
    fs::write(&ledger, r#"{"req-a":{"recordID":"rec-a","destinationID":"personal/capture","sensitivity":"restricted","exportEligible":true,"lanEligible":true},"req-b":{"recordID":"rec-b","destinationID":"personal/capture","sensitivity":"secret","exportEligible":false,"lanEligible":false}}"#).unwrap();
    assert_eq!(coordinator.refresh_eligibility(), json!({"outcome":"updated","eligibleCount":0,"ineligibleCount":2}));
}
