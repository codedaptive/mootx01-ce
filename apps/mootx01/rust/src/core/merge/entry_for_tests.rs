// codechi:test zit
use super::*;
use super::super::test_support::client;

#[test]
fn proxy_bridge_entry_shape() {
    let e = entry_for(&client("claude-desktop"), "/usr/local/bin/mootx01", "http://127.0.0.1:4242");
    assert_eq!(e["command"], "/usr/local/bin/mootx01");
    assert_eq!(e["args"], serde_json::json!(["proxy"]));
    assert_eq!(e["env"], serde_json::json!({}));
}
