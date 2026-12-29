// codechi:test rit
use super::transfer_dispatch;
use crate::test_support::community::transfer::encode_base64;
use serde_json::{json, Value};

fn cases() -> Vec<(&'static str, Value)> {
    vec![
        ("moot_community_transfer_import_source", json!({"bookmark":"dGVzdA==", "displayName":"test"})),
        ("moot_community_transfer_import_plan", json!({"bookmark":"dGVzdA=="})),
        ("moot_community_transfer_import_execute", json!({"planToken":"abc:def"})),
        ("moot_community_transfer_export_destination", json!({"bookmark":"dGVzdA==", "fileName":"test.json"})),
        ("moot_community_transfer_export_scopes", json!({})),
        ("moot_community_transfer_export_plan", json!({"bookmark":"dGVzdA==", "fileName":"test.json", "scopeToken":"eligible-all"})),
        ("moot_community_transfer_export_execute", json!({"planToken":"abc:def"})),
        ("moot_community_transfer_job_status", json!({"jobID":"some-id"})),
        ("moot_community_transfer_job_cancel", json!({"jobID":"some-id"})),
    ]
}

fn invalid(name: &str, arguments: &Value, message: &str) {
    let error = transfer_dispatch(None, name, arguments).unwrap_err();
    assert_eq!((error.code, error.message.as_str(), error.data), (-32602, message, None), "{name}: {arguments}");
}

#[test]
fn unknown_fields_fail_closed() {
    for (name, mut args) in cases() {
        args["extra"] = json!(true);
        let message = if name.ends_with("export_scopes") {
            format!("{name}: unexpected argument field(s): extra")
        } else {
            format!("{name}: unknown argument field 'extra'")
        };
        invalid(name, &args, &message);
    }
}

#[test]
fn non_objects_and_unknown_fields_precede_type_checks() {
    for (name, _) in cases() {
        let object_message = if name.ends_with("export_scopes") {
            format!("{name}: arguments must be an empty object")
        } else {
            format!("{name}: arguments must be an object")
        };
        invalid(name, &json!(null), &object_message);
        if !name.ends_with("export_scopes") {
            invalid(name, &json!({"extra":true}), &format!("{name}: unknown argument field 'extra'"));
        }
    }
}

#[test]
fn bookmarks_must_be_nonempty_strict_base64() {
    for (name, mut args) in cases().into_iter().filter(|(_, args)| args.get("bookmark").is_some()) {
        for value in [None, Some(json!(null)), Some(json!("")), Some(json!("%%%")), Some(json!("dGVzdA==\n")), Some(json!("dGVzdA"))] {
            match value { Some(v) => args["bookmark"] = v, None => { args.as_object_mut().unwrap().remove("bookmark"); } }
            invalid(name, &args, &format!("{name}: 'bookmark' must be a non-empty base64-encoded string"));
        }
    }
}

#[test]
fn required_text_fields_must_be_nonempty_strings() {
    for (name, original) in cases() {
        for field in ["displayName", "fileName", "scopeToken", "planToken", "jobID"] {
            if original.get(field).is_none() { continue; }
            for value in [None, Some(json!(null)), Some(json!("")), Some(json!(42))] {
                let mut args = original.clone();
                match value { Some(v) => args[field] = v, None => { args.as_object_mut().unwrap().remove(field); } }
                invalid(name, &args, &format!("{name}: '{field}' must be a non-empty string"));
            }
        }
    }
}

#[test]
fn export_scopes_accepts_only_empty_object() {
    let name = "moot_community_transfer_export_scopes";
    invalid(name, &json!([]), "moot_community_transfer_export_scopes: arguments must be an empty object");
    invalid(name, &json!({"x":1}), "moot_community_transfer_export_scopes: unexpected argument field(s): x");
    assert!(transfer_dispatch(None, name, &json!({})).is_ok());
}

#[test]
fn contract_shape_valid() {
    for (name, args) in cases() {
        assert_eq!(transfer_dispatch(None, name, &args).unwrap(), json!({
            "content":[{"type":"text", "text":"{\"outcome\":\"failed\",\"reason\":\"daemon-blocked\"}"}],
            "structuredContent":{"outcome":"failed", "reason":"daemon-blocked"}
        }), "{name}");
    }
}

#[test]
fn unknown_transfer_method_is_not_found() {
    let error = transfer_dispatch(None, "moot_community_transfer_x", &json!({})).unwrap_err();
    assert_eq!((error.code, error.message.as_str(), error.data), (-32601, "Method not found: moot_community_transfer_x", None));
}

#[test]
fn test_base64_encoder_matches_hand_literals() {
    for (bytes, text) in [(&b""[..], ""), (b"f", "Zg=="), (b"fo", "Zm8="), (b"foo", "Zm9v"), (b"test", "dGVzdA=="), (&[251, 255][..], "+/8=")] {
        assert_eq!(encode_base64(bytes), text);
    }
}
