//! `moot_community_estate_inspect`: needs-creation, reopen, the corrupt-estate
//! diagnosis, the migration state across a reconnect, and a malformed sidecar.
//!
//! Integration group: the coordinator reads the estate file and its sidecars in a temporary directory.

use genius_locus_kit::estate_format::EstateFormatVersion;
use mootx01_cli::community::estate_lifecycle::EstateOpenFailure;
use mootx01_cli::test_support::community::{call, make_dispatch, seed, setup, setup_failing, ESTATE, OP, PLAN};
use serde_json::json;
use std::fs;
use std::sync::atomic::Ordering;
use uuid::Uuid;

#[test]
fn a3_e1_fresh_root_inspect_returns_needs_creation() {
    let (_dir, opener, d) = setup(false);
    assert_eq!(call(&d, "inspect", json!({})), json!({"state":"needsCreation"}));
    assert_eq!(opener.calls.load(Ordering::SeqCst), 0);
}
#[test]
fn a3_e4_reopen_returns_same_identity() {
    let (dir, opener, first) = setup(false);
    let created = call(&first, "create", json!({"name":"Reopen Test"}));
    let reopened = call(&make_dispatch(&dir, opener), "inspect", json!({}));
    assert_eq!(created["receipt"]["estate"]["id"], ESTATE);
    assert_eq!(reopened, created);
}
#[test]
fn a3_e5_corrupt_estate_returns_bounded_diagnosis_and_choices() {
    let (dir, _, d) = setup(true);
    fs::write(dir.path().join("estate.sqlite"), b"damaged").unwrap();
    assert_eq!(call(&d, "inspect", json!({})), json!({
        "state":"corrupt", "estate":{"id":"00000000-0000-0000-0000-000000000000","name":"Unknown","schemaVersion":"1.1"},
        "diagnosis":"The canonical store failed its integrity check; no replacement estate was created.",
        "choices":[{"id":"restore-last-good","title":"Restore last verified snapshot","consequence":"Replaces damaged canonical state with the last verified snapshot.","isDestructive":true}]
    }));
}
#[test]
fn a3_e7_migration_state_survives_reconnect() {
    let (dir, opener, first) = setup(false);
    seed(&dir);
    drop(first);
    let second = make_dispatch(&dir, opener);
    assert_eq!(call(&second, "inspect", json!({})), json!({"state":"migrating","progress":{
        "operationID":OP,"plan":{"id":PLAN,"estate":{"id":ESTATE,"name":"Reconnect Test Estate","schemaVersion":"1.0"},"sourceVersion":"1.0","targetVersion":"1.1","expectedEffect":"Preserves canonical records while adding Community 1.1 policy metadata."},"completedUnits":4,"totalUnits":10
    }}));
}
#[test]
fn community_malformed_operation_sidecar_is_ignored() {
    let (dir, _, d) = setup(false);
    fs::write(dir.path().join("operation-state.json"), b"not json").unwrap();
    assert_eq!(call(&d, "inspect", json!({})), json!({"state":"needsCreation"}));
}
#[test]
fn community_inspect_reports_each_open_failure() {
    let effect = "Run mootx01 upgrade with the estate stopped; it brings the estate to this build's format.";
    let target = EstateFormatVersion::CURRENT.to_string();
    let metadata = r#"{"name":"a/b é","schemaVersion":"1.0","receiptID":"30000000-0000-0000-0000-000000000001"}"#;
    for (failure, sidecar, expected) in [
        (EstateOpenFailure::UpgradeRequired { found: None }, None, json!({"state":"migrationRequired","plan":{
            "id":"<uuid>","estate":{"id":"00000000-0000-0000-0000-000000000000","name":"Unknown","schemaVersion":"none"},
            "sourceVersion":"none","targetVersion":target,"expectedEffect":effect}})),
        (EstateOpenFailure::UpgradeRequired { found: None }, Some(metadata), json!({"state":"migrationRequired","plan":{
            "id":"<uuid>","estate":{"id":"00000000-0000-0000-0000-000000000000","name":"a/b é","schemaVersion":"none"},
            "sourceVersion":"none","targetVersion":target,"expectedEffect":effect}})),
        (EstateOpenFailure::UpgradeRequired { found: Some(EstateFormatVersion { major: 1, minor: 18 }) }, None, json!({"state":"migrationRequired","plan":{
            "id":"<uuid>","estate":{"id":"00000000-0000-0000-0000-000000000000","name":"Unknown","schemaVersion":"1.18"},
            "sourceVersion":"1.18","targetVersion":target,"expectedEffect":effect}})),
        (EstateOpenFailure::FormatUnsupported, None, json!({"state":"blocked","reason":"format-unsupported"})),
        (EstateOpenFailure::Unexpected, None, json!({
            "state":"corrupt", "estate":{"id":"00000000-0000-0000-0000-000000000000","name":"Unknown","schemaVersion":"1.1"},
            "diagnosis":"An unexpected error prevented the estate from opening.",
            "choices":[{"id":"restore-last-good","title":"Restore last verified snapshot","consequence":"Replaces damaged canonical state with the last verified snapshot.","isDestructive":true}]
        })),
    ] {
        let (dir, _, d) = setup_failing(failure);
        fs::write(dir.path().join("estate.sqlite"), b"estate").unwrap();
        if let Some(sidecar) = sidecar { fs::write(dir.path().join("estate-metadata.json"), sidecar).unwrap(); }
        let mut result = call(&d, "inspect", json!({}));
        if let Some(id) = result.pointer_mut("/plan/id") {
            assert!(Uuid::parse_str(id.as_str().unwrap()).is_ok(), "{failure:?} plan id {id}");
            *id = json!("<uuid>");
        }
        assert_eq!(result, expected, "{failure:?} sidecar {sidecar:?}");
    }
}
