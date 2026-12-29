//! `moot_community_estate_create`: the ready receipt, the refusal over an
//! existing estate file, and no metadata after a failed open.
//!
//! Integration group: the coordinator writes the estate file and its metadata sidecar in a temporary directory.

use mootx01_cli::test_support::community::{call, setup, ESTATE};
use serde_json::json;
use std::fs;
use std::sync::atomic::Ordering;
use uuid::Uuid;

#[test]
fn a3_e2_create_returns_ready_with_identity() {
    let (_dir, opener, d) = setup(false);
    let result = call(&d, "create", json!({"name":"Test Estate"}));
    assert_eq!(result["state"], "ready");
    assert_eq!(result["receipt"]["estate"], json!({"id":ESTATE,"name":"Test Estate","schemaVersion":"1.1"}));
    assert_eq!(Uuid::parse_str(result["receipt"]["receiptID"].as_str().unwrap()).unwrap().get_version_num(), 4);
    assert_eq!(opener.calls.load(Ordering::SeqCst), 1);
}
#[test]
fn a3_e3_create_existing_estate_is_refused_without_opener() {
    let (dir, opener, d) = setup(false);
    fs::write(dir.path().join("estate.sqlite"), b"corrupt existing file").unwrap();
    assert_eq!(call(&d, "create", json!({"name":"Second"})), json!({"state":"blocked","reason":"action-refused"}));
    assert_eq!(opener.calls.load(Ordering::SeqCst), 0);
    assert_eq!(fs::read(dir.path().join("estate.sqlite")).unwrap(), b"corrupt existing file");
    assert!(!dir.path().join("estate-metadata.json").exists());
}
#[test]
fn community_create_failure_does_not_write_metadata() {
    let (dir, _, d) = setup(true);
    let result = call(&d, "create", json!({"name":"Broken"}));
    assert_eq!(result["state"], "corrupt");
    assert_eq!(result["estate"]["name"], "Broken");
    assert_eq!(result["estate"]["schemaVersion"], "1.1");
    assert_eq!(Uuid::parse_str(result["estate"]["id"].as_str().unwrap()).unwrap().get_version_num(), 4);
    assert!(!dir.path().join("estate-metadata.json").exists());
}
