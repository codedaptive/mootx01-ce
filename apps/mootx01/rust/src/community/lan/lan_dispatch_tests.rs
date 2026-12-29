// codechi:test zut
use super::*;
use serde_json::json;

#[test]
fn all_tools_validate_arguments_before_fallback() {
    for name in ["moot_community_lan_status", "moot_community_lan_policy", "moot_community_lan_start", "moot_community_lan_stop", "moot_community_lan_refresh_eligibility"] {
        for args in [json!(null), json!({"unexpected":true})] {
            assert_eq!(lan_dispatch(None, name, &args).unwrap_err().code, -32602, "{name}");
        }
    }
}

#[test]
fn missing_coordinator_fallbacks_are_exact() {
    for (name, expected) in [
        ("moot_community_lan_status", json!({"state":"failed","reason":"daemon-blocked"})),
        ("moot_community_lan_policy", json!({"eligibleCount":0,"ineligibleCount":0,"policyDescription":"Only explicitly LAN-eligible and export-eligible records below restricted sensitivity are served."})),
        ("moot_community_lan_start", json!({"outcome":"failed","reason":"daemon-blocked"})),
        ("moot_community_lan_stop", json!({"outcome":"failed","reason":"daemon-blocked"})),
        ("moot_community_lan_refresh_eligibility", json!({"outcome":"failed","reason":"daemon-blocked"})),
    ] {
        assert_eq!(lan_dispatch(None, name, &json!({})).unwrap(), expected, "{name}");
    }
}
