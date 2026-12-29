//! `moot_community_estate_migrate`: refused, with no operation sidecar
//! written.
//!
//! Integration group: it checks for the operation sidecar in a temporary directory.

use mootx01_cli::test_support::community::{call, setup, PLAN};
use serde_json::json;

#[test]
fn a3_e7b_migrate_refuses_without_persisting() {
    let (dir, _, d) = setup(false);
    assert_eq!(call(&d, "migrate", json!({"planID":PLAN})), json!({"state":"blocked","reason":"migration-interrupted"}));
    assert!(!dir.path().join("operation-state.json").exists());
    assert_eq!(call(&d, "inspect", json!({})), json!({"state":"needsCreation"}));
}
