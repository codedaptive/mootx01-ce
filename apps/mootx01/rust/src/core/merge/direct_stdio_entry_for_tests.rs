// codechi:test zit
use super::*;
use super::super::test_support::client;

#[test]
fn direct_stdio_entry_shape_is_explicit_and_carries_vault_posture() {
    let e = direct_stdio_entry_for(&client("claude-code"), "/usr/local/bin/mootx01", true);
    assert_eq!(e["command"], "/usr/local/bin/mootx01");
    assert_eq!(e["args"], serde_json::json!(["serve"]));
    assert_eq!(e["env"]["MOOTX01_VAULT"], "0");
    assert_eq!(e["env"]["MOOTX01_HTTP_PORT"], "");
    assert!(e.get("url").is_none());
}

#[test]
fn opencode_direct_stdio_uses_local_command_vector_schema() {
    let e = direct_stdio_entry_for(&client("opencode"), "/usr/local/bin/mootx01", true);
    assert_eq!(e["type"], "local");
    assert_eq!(
        e["command"],
        serde_json::json!(["/usr/local/bin/mootx01", "serve"])
    );
    assert_eq!(e["environment"]["MOOTX01_VAULT"], "0");
    assert_eq!(e["environment"]["MOOTX01_HTTP_PORT"], "");
    assert!(e.get("url").is_none());
}
