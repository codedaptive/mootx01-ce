//! `lan_dispatch`: unknown fields and an unknown tool name with and without a
//! coordinator, and each route reaching the coordinator.
//!
//! Integration group: the coordinator reads the capture ledger from a temporary layout directory.

use mootx01_cli::community::lan::CommunityLanCoordinator;
use mootx01_cli::test_support::community::lan::lan_dispatch;
use serde_json::json;

#[test]
fn unknown_fields_fail_closed() {
    let dir = tempfile::tempdir().unwrap();
    let coordinator = CommunityLanCoordinator::new(dir.path().to_path_buf());
    for (name, args) in [
        ("moot_community_lan_status", json!({"unexpectedField":"value"})),
        ("moot_community_lan_start", json!({"unknown":true})),
    ] {
        for lan in [Some(&coordinator), None] {
            assert_eq!(lan_dispatch(lan, name, &args).unwrap_err().code, -32602);
        }
    }
}

#[test]
fn unknown_lan_name_is_method_not_found() {
    let dir = tempfile::tempdir().unwrap();
    let coordinator = CommunityLanCoordinator::new(dir.path().to_path_buf());
    for lan in [Some(&coordinator), None] {
        let error = lan_dispatch(lan, "moot_community_lan_unknown", &json!({})).unwrap_err();
        assert_eq!((error.code, error.message.as_str()), (-32601, "Method not found: moot_community_lan_unknown"));
    }
}

#[test]
fn routes_reach_the_coordinator() {
    let dir = tempfile::tempdir().unwrap();
    let coordinator = CommunityLanCoordinator::new(dir.path().to_path_buf());
    for (name, expected) in [
        ("moot_community_lan_status", json!({"state":"stopped"})),
        ("moot_community_lan_policy", json!({"eligibleCount":0,"ineligibleCount":0,"policyDescription":"Only explicitly LAN-eligible and export-eligible records below restricted sensitivity are served."})),
        ("moot_community_lan_start", json!({"outcome":"denied","reason":"lan-authority-missing"})),
        ("moot_community_lan_stop", json!({"outcome":"stopped"})),
        ("moot_community_lan_refresh_eligibility", json!({"outcome":"updated","eligibleCount":0,"ineligibleCount":0})),
    ] {
        assert_eq!(lan_dispatch(Some(&coordinator), name, &json!({})).unwrap(), expected, "{name}");
    }
}
