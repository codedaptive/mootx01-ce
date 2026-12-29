// codechi:test zut
use super::obsidian_dispatch;
use serde_json::json;

#[test]
fn obsidian_tools_without_coordinator() {
    for (name, args, content, text) in [
        ("status", json!({}), json!({"state":"blocked","reason":"daemon-blocked"}), "{\"reason\":\"daemon-blocked\",\"state\":\"blocked\"}"),
        ("authorization", json!({}), json!({"state":"missing"}), "{\"state\":\"missing\"}"),
        ("select_vault", json!({"bookmark":"Ym9va21hcms=","displayName":"Vault"}), json!({"outcome":"denied","reason":"daemon-blocked"}), "{\"outcome\":\"denied\",\"reason\":\"daemon-blocked\"}"),
        ("enable", json!({}), json!({"outcome":"refused","reason":"daemon-blocked"}), "{\"outcome\":\"refused\",\"reason\":\"daemon-blocked\"}"),
        ("disable", json!({}), json!({"outcome":"failed","reason":"daemon-blocked"}), "{\"outcome\":\"failed\",\"reason\":\"daemon-blocked\"}"),
        ("retry", json!({}), json!({"outcome":"refused","reason":"daemon-blocked"}), "{\"outcome\":\"refused\",\"reason\":\"daemon-blocked\"}"),
    ] {
        assert_eq!(obsidian_dispatch(None, &format!("moot_community_obsidian_{name}"), &args).unwrap(), json!({"content":[{"type":"text","text":text}],"structuredContent":content}), "{name}");
    }
}

#[test]
fn unknown_fields_fail_closed() {
    for name in ["status", "authorization", "enable", "disable", "retry"] {
        let tool = format!("moot_community_obsidian_{name}");
        for (args, message) in [(json!(null), format!("{tool}: arguments must be an empty object")), (json!({"extra":true}), format!("{tool}: unexpected argument field(s): extra"))] {
            let error = obsidian_dispatch(None, &tool, &args).unwrap_err();
            assert_eq!((error.code, error.message, error.data), (-32602, message, None));
        }
    }
    let tool = "moot_community_obsidian_select_vault";
    for (args, suffix) in [
        (json!(null), "arguments must be an object"),
        (json!({"extra":true}), "unknown argument field 'extra'"),
        (json!({}), "'bookmark' must be a non-empty base64-encoded string"),
        (json!({"bookmark":"%%%", "displayName":""}), "'bookmark' must be a non-empty base64-encoded string"),
        (json!({"bookmark":"Ym9va21hcms="}), "'displayName' must be a non-empty string"),
        (json!({"bookmark":"Ym9va21hcms=", "displayName":""}), "'displayName' must be a non-empty string"),
        (json!({"bookmark":false, "displayName":4, "extra":true}), "unknown argument field 'extra'"),
    ] {
        let error = obsidian_dispatch(None, tool, &args).unwrap_err();
        assert_eq!((error.code, error.message, error.data), (-32602, format!("{tool}: {suffix}"), None));
    }
}

#[test]
fn unknown_method_is_not_found() {
    let error = obsidian_dispatch(None, "moot_community_obsidian_unknown", &json!({})).unwrap_err();
    assert_eq!((error.code, error.message.as_str(), error.data), (-32601, "Method not found: moot_community_obsidian_unknown", None));
}
