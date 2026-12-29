// codechi:test rit
use super::*;
use crate::core::permissions::{grant, grant_tiered};
use crate::core::permissions::test_support::tmp;

#[test]
fn revoke_strips_only_ours() {
    let dir = tmp("revoke");
    let p = dir.join("settings.json");
    grant(&p).unwrap();
    // Seed a foreign entry after granting.
    let mut v: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&p).unwrap()).unwrap();
    v["permissions"]["allow"]
        .as_array_mut()
        .unwrap()
        .push(serde_json::json!("WebFetch"));
    std::fs::write(&p, serde_json::to_string_pretty(&v).unwrap()).unwrap();

    let removed = revoke(&p).unwrap();
    assert!(removed >= 50);
    let v: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&p).unwrap()).unwrap();
    let allow = v["permissions"]["allow"].as_array().unwrap();
    assert_eq!(allow.len(), 1);
    assert_eq!(allow[0], "WebFetch");
}

#[test]
fn revoke_strips_both_namespace_prefixes() {
    let dir = tmp("revoke-both-ns");
    let p = dir.join("settings.json");
    grant_tiered(&p).unwrap();
    let removed = revoke(&p).unwrap();
    assert!(removed >= 100, "expected both-namespace entries removed, got {removed}");
    let v: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&p).unwrap()).unwrap();
    for key in ["allow", "ask", "deny"] {
        let list = v["permissions"][key].as_array().cloned().unwrap_or_default();
        assert!(
            list.iter().all(|e| {
                let s = e.as_str().unwrap();
                !s.starts_with(PREFIX) && !s.starts_with(PLUGIN_PREFIX)
            }),
            "{key} must hold no entries of ours in either namespace"
        );
    }
}
