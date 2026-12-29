//! `moot_community_estate_open`: a missing or mismatched estate, a failed
//! open, and metadata written with Swift's keys.
//!
//! Integration group: the coordinator reads the estate file and its metadata sidecar in a temporary directory.

use genius_locus_kit::estate_format::EstateFormatVersion;
use mootx01_cli::community::estate_lifecycle::EstateOpenFailure;
use mootx01_cli::test_support::community::{call, setup, setup_failing, ESTATE, OP};
use mootx01_cli::community::review::CommunityReviewUnlock;
use locus_kit::adjectives::AdjectiveSensitivity;
use serde_json::json;
use std::fs;
use std::sync::atomic::Ordering;
use uuid::Uuid;

#[test]
fn a3_e6_open_absent_estate_returns_estate_missing() {
    let (_dir, opener, d) = setup(false);
    assert_eq!(call(&d, "open", json!({"estateID":ESTATE})), json!({"state":"blocked","reason":"estate-missing"}));
    assert_eq!(opener.calls.load(Ordering::SeqCst), 0);
}
#[test]
fn community_open_mismatched_id_is_missing() {
    let (dir, _, d) = setup(false);
    fs::write(dir.path().join("estate.sqlite"), b"estate").unwrap();
    assert_eq!(call(&d, "open", json!({"estateID":OP})), json!({"state":"blocked","reason":"estate-missing"}));
}
#[test]
fn community_open_failure_reports_requested_id() {
    let (dir, _, d) = setup(true);
    fs::write(dir.path().join("estate.sqlite"), b"damaged").unwrap();
    let result = call(&d, "open", json!({"estateID":OP}));
    assert_eq!(result["state"], "corrupt");
    assert_eq!(result["estate"], json!({"id":OP,"name":"Unknown","schemaVersion":"1.1"}));
    assert_eq!(result["diagnosis"], "The canonical store failed its integrity check; no replacement estate was created.");
}
#[test]
fn community_open_reads_swift_metadata_keys() {
    let (dir, _, d) = setup(false);
    fs::write(dir.path().join("estate.sqlite"), b"estate").unwrap();
    fs::write(dir.path().join("estate-metadata.json"), r#"{"name":"a/b é","schemaVersion":"1.0","receiptID":"30000000-0000-0000-0000-000000000001"}"#).unwrap();
    let result = d.dispatch("moot_community_estate_open", &json!({"estateID":ESTATE}), &CommunityReviewUnlock::new(AdjectiveSensitivity::Normal, false)).unwrap();
    assert_eq!(result["structuredContent"], json!({"state":"ready","receipt":{"estate":{"id":ESTATE,"name":"a/b é","schemaVersion":"1.0"},"receiptID":"30000000-0000-0000-0000-000000000001"}}));
    assert_eq!(result["content"][0]["text"], r#"{"receipt":{"estate":{"id":"10000000-0000-0000-0000-000000000002","name":"a\/b é","schemaVersion":"1.0"},"receiptID":"30000000-0000-0000-0000-000000000001"},"state":"ready"}"#);
}
#[test]
fn community_open_reports_each_open_failure() {
    let effect = "Run mootx01 upgrade with the estate stopped; it brings the estate to this build's format.";
    let target = EstateFormatVersion::CURRENT.to_string();
    let metadata = r#"{"name":"a/b é","schemaVersion":"1.0","receiptID":"30000000-0000-0000-0000-000000000001"}"#;
    for (failure, sidecar, expected) in [
        (EstateOpenFailure::UpgradeRequired { found: None }, None, json!({"state":"migrationRequired","plan":{
            "id":"<uuid>","estate":{"id":OP,"name":"Unknown","schemaVersion":"none"},
            "sourceVersion":"none","targetVersion":target,"expectedEffect":effect}})),
        (EstateOpenFailure::UpgradeRequired { found: None }, Some(metadata), json!({"state":"migrationRequired","plan":{
            "id":"<uuid>","estate":{"id":OP,"name":"a/b é","schemaVersion":"none"},
            "sourceVersion":"none","targetVersion":target,"expectedEffect":effect}})),
        (EstateOpenFailure::UpgradeRequired { found: Some(EstateFormatVersion { major: 1, minor: 18 }) }, None, json!({"state":"migrationRequired","plan":{
            "id":"<uuid>","estate":{"id":OP,"name":"Unknown","schemaVersion":"1.18"},
            "sourceVersion":"1.18","targetVersion":target,"expectedEffect":effect}})),
        (EstateOpenFailure::FormatUnsupported, None, json!({"state":"blocked","reason":"format-unsupported"})),
        (EstateOpenFailure::Unexpected, None, json!({
            "state":"corrupt", "estate":{"id":OP,"name":"Unknown","schemaVersion":"1.1"},
            "diagnosis":"An unexpected error prevented the estate from opening.",
            "choices":[{"id":"restore-last-good","title":"Restore last verified snapshot","consequence":"Replaces damaged canonical state with the last verified snapshot.","isDestructive":true}]
        })),
    ] {
        let (dir, _, d) = setup_failing(failure);
        fs::write(dir.path().join("estate.sqlite"), b"estate").unwrap();
        if let Some(sidecar) = sidecar { fs::write(dir.path().join("estate-metadata.json"), sidecar).unwrap(); }
        let mut result = call(&d, "open", json!({"estateID":OP}));
        if let Some(id) = result.pointer_mut("/plan/id") {
            assert!(Uuid::parse_str(id.as_str().unwrap()).is_ok(), "{failure:?} plan id {id}");
            *id = json!("<uuid>");
        }
        assert_eq!(result, expected, "{failure:?} sidecar {sidecar:?}");
    }
}
