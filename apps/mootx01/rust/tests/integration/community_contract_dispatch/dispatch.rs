//! `CommunityDispatch`: the routes to the transfer and LAN coordinators, the
//! identity frame against the contract fixture, and the estate tools' argument
//! refusals over a lifecycle coordinator.
//!
//! Integration group: the transfer and LAN coordinators keep their files in temporary directories, the identity case
//! reads the contract fixture from disk, and the lifecycle case writes its estate file in a temporary directory.

use mootx01_cli::test_support::community::{dispatch, root, setup, ESTATE, OP, PLAN};
use mootx01_cli::community::review::CommunityReviewUnlock;
use mootx01_cli::community::lan::CommunityLanCoordinator;
use std::sync::Arc;
use locus_kit::adjectives::AdjectiveSensitivity;
use serde_json::{json, Value};
use std::fs;
use std::sync::atomic::Ordering;

#[test]
fn transfer_routes_to_the_coordinator_when_one_is_set() {
    use mootx01_cli::test_support::community::transfer::{encode_base64, fixed_clock, EstateCall, FakeTransferEstate, InlineRunner};
    use mootx01_cli::community::transfer::CommunityTransferCoordinator;
    let (layout, target) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    let estate = Arc::new(FakeTransferEstate::default());
    let transfer = CommunityTransferCoordinator::new(estate.clone(), Arc::new(InlineRunner), layout.path().to_path_buf(), Arc::new(fixed_clock));
    let d = dispatch().with_transfer(Arc::new(transfer));
    let unlock = CommunityReviewUnlock::new(AdjectiveSensitivity::Normal, false);
    let call = |name: &str, args: Value| d.dispatch(&format!("moot_community_transfer_{name}"), &args, &unlock).unwrap()["structuredContent"].clone();
    let bookmark = encode_base64(format!("file://{}", target.path().display()).as_bytes());
    assert_eq!(call("export_destination", json!({"bookmark":bookmark, "fileName":"routed.json"})), json!({"outcome":"selected"}));
    let plan = call("export_plan", json!({"bookmark":bookmark, "fileName":"routed.json", "scopeToken":"eligible-all"}));
    assert_eq!(plan["outcome"], "planned");
    assert_eq!(call("export_execute", json!({"planToken":plan["plan"]["planToken"]}))["outcome"], "submitted");
    assert!(estate.calls.lock().unwrap().contains(&EstateCall::Export(target.path().join("routed.json"), vault_kit::VaultExportScope::Exportable, 1_700_000_000_000)));
    assert_eq!(call("job_status", json!({"jobID":"no-such-job"})), json!({"outcome":"notFound"}));
}

#[test]
fn lan_status_routes_with_and_without_coordinator() {
    let dir = tempfile::tempdir().unwrap();
    let with_lan = dispatch().with_lan(Arc::new(CommunityLanCoordinator::new(dir.path().to_path_buf())));
    let without_lan = dispatch();
    let unlock = CommunityReviewUnlock::new(AdjectiveSensitivity::Normal, false);
    assert_eq!(with_lan.dispatch("moot_community_lan_status", &json!({}), &unlock).unwrap(), json!({"state":"stopped"}));
    assert_eq!(without_lan.dispatch("moot_community_lan_status", &json!({}), &unlock).unwrap(), json!({"state":"failed","reason":"daemon-blocked"}));
}

#[test]
fn a1b_c1_identity_matches_fixture_and_text_frame() {
    let fixture: Value = serde_json::from_slice(&fs::read(root().join("fixtures/identity.json")).unwrap()).unwrap();
    let mut expected = fixture["cases"].as_array().unwrap().iter()
        .find(|case| case["id"] == "identity-exact-match").unwrap()["result"].clone();
    expected["fixtureDigest"] = json!("698a528364a17ba98e5376ac194704a500d4520cbc03958de9532a6291d9e27b");
    let result = dispatch().dispatch("moot_community_contract_identity", &json!({}), &CommunityReviewUnlock::new(AdjectiveSensitivity::Normal, false)).unwrap();
    assert_eq!(result["structuredContent"], expected);
    assert_eq!(result["content"], json!([{"type":"text","text":"{\"contractID\":\"com.simple-machines.mootx01.community\",\"contractVersion\":\"1.4.0\",\"daemonInstanceID\":\"10000000-0000-0000-0000-000000000001\",\"estateID\":\"10000000-0000-0000-0000-000000000002\",\"fixtureDigest\":\"698a528364a17ba98e5376ac194704a500d4520cbc03958de9532a6291d9e27b\",\"fixtureDigestAlgorithm\":\"sha256\"}"}]));
}

#[test]
fn a3_e10_unknown_argument_fields_fail_closed() {
    let (dir, opener, d) = setup(false);
    fs::write(dir.path().join("estate.sqlite"), b"estate").unwrap();
    for (tool, arguments, message) in [
        ("inspect", json!({"extra":true}), "moot_community_estate_inspect: unexpected argument field(s): extra"),
        ("create", json!({"name":"x","extra":true}), "moot_community_estate_create: unknown argument field 'extra'"),
        ("open", json!({"estateID":ESTATE,"extra":true}), "moot_community_estate_open: unknown argument field 'extra'"),
        ("migrate", json!({"planID":PLAN,"extra":true}), "moot_community_estate_migrate: unknown argument field 'extra'"),
        ("recover", json!({"choiceID":"restore-last-good","extra":true}), "moot_community_estate_recover: unknown argument field 'extra'"),
        ("cancel", json!({"operationID":OP,"extra":true}), "moot_community_estate_cancel: unknown argument field 'extra'"),
    ] {
        let error = d.dispatch(&format!("moot_community_estate_{tool}"), &arguments, &CommunityReviewUnlock::new(AdjectiveSensitivity::Normal, false)).unwrap_err();
        assert_eq!(error.code, -32602, "{tool}");
        assert_eq!(error.message, message, "{tool}");
        assert_eq!(error.data, None);
    }
    assert_eq!(opener.calls.load(Ordering::SeqCst), 0);
}
