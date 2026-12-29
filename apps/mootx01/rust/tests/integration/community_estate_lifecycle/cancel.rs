//! `moot_community_estate_cancel`: a matching cancel marks the operation
//! cancelled and resumable, and an unknown or wrong id is blocked.
//!
//! Integration group: the coordinator reads and writes the operation sidecar in a temporary directory.

use mootx01_cli::test_support::community::{call, seed, setup, OP, OPERATION, PLAN};
use serde_json::{json, Value};
use std::fs;

#[test]
fn a3_e9_cancel_returns_cancelled_resumable() {
    let (dir, _, d) = setup(false);
    seed(&dir);
    assert_eq!(call(&d, "cancel", json!({"operationID":OP})), json!({"state":"cancelled","resumable":true}));
    let saved: Value = serde_json::from_slice(&fs::read(dir.path().join("operation-state.json")).unwrap()).unwrap();
    assert_eq!(saved["kind"], "cancelled");
    assert_eq!(saved["resumable"], true);
    assert_eq!(call(&d, "inspect", json!({})), json!({"state":"needsCreation"}));
    assert_eq!(call(&d, "cancel", json!({"operationID":OP})), json!({"state":"cancelled","resumable":false}));
}
#[test]
fn a3_e9b_cancel_unknown_operation_returns_blocked() {
    let (_dir, _, d) = setup(false);
    assert_eq!(call(&d, "cancel", json!({"operationID":OP})), json!({"state":"blocked","reason":"operation-cancelled"}));
}
#[test]
fn community_cancel_wrong_id_preserves_operation() {
    let (dir, _, d) = setup(false);
    seed(&dir);
    assert_eq!(call(&d, "cancel", json!({"operationID":PLAN})), json!({"state":"blocked","reason":"operation-cancelled"}));
    assert_eq!(fs::read_to_string(dir.path().join("operation-state.json")).unwrap(), OPERATION);
}
