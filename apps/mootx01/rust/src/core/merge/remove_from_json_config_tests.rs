// codechi:test zit
use super::*;
use super::super::test_support::tmp;

#[test]
fn json_remove_round_trip() {
    let dir = tmp("json-rm");
    let p = dir.join("c.json");
    std::fs::write(&p, br#"{"mcpServers":{"mootx01":{"url":"u"},"other":{}}}"#).unwrap();
    assert!(remove_from_json_config(&p, "mcpServers", "mootx01").unwrap());
    let v: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&p).unwrap()).unwrap();
    assert!(v["mcpServers"].get("mootx01").is_none());
    assert!(v["mcpServers"].get("other").is_some());
    assert!(!remove_from_json_config(&p, "mcpServers", "mootx01").unwrap());
}
