// codechi:test zit
use std::collections::BTreeMap;

use serde_json::json;
use serving_lib::{tools_call, JSONRPCError, JsonValue};

use super::support::{jv, StandInHost};

#[test]
fn tools_call_reads_the_envelope_and_hands_the_call_to_the_host() {
    let missing = || Err(JSONRPCError::new(-32602, "tools/call requires a 'name' parameter"));
    let done = || Ok(JsonValue::String("done".into()));
    let empty = || JsonValue::Object(BTreeMap::new());
    let object = |value| jv(value).as_object().unwrap().clone();
    let rows = vec![
        (None, missing(), vec![]),
        (Some(json!([1])), missing(), vec![]),
        (Some(json!({})), missing(), vec![]),
        (Some(json!({"name": 3})), missing(), vec![]),
        (Some(json!({"name": "t"})), done(), vec![("t".into(), empty(), object(json!({"name": "t"})))]),
        (Some(json!({"name": "t", "arguments": {"k": 1}})), done(),
            vec![("t".into(), jv(json!({"k": 1})), object(json!({"name": "t", "arguments": {"k": 1}})))]),
        (Some(json!({"name": "t", "arguments": [1]})), done(),
            vec![("t".into(), jv(json!([1])), object(json!({"name": "t", "arguments": [1]})))]),
        (Some(json!({"name": "t", "arguments": {"q": "x"}, "schema_version": "v.1.2"})), done(),
            vec![("t".into(), jv(json!({"q": "x"})), object(json!({"name": "t", "arguments": {"q": "x"}, "schema_version": "v.1.2"})))]),
        (Some(json!({"name": "t", "arguments": {"q": "x"}, "schema_version": 7})), done(),
            vec![("t".into(), jv(json!({"q": "x"})), object(json!({"name": "t", "arguments": {"q": "x"}, "schema_version": 7})))]),
        (Some(json!({"name": "t", "arguments": {"q": "x"}, "schema_version": "v.1.2", "unknown": {"nested": [1, true]}})), done(),
            vec![("t".into(), jv(json!({"q": "x"})), object(json!({"name": "t", "arguments": {"q": "x"}, "schema_version": "v.1.2", "unknown": {"nested": [1, true]}})))]),
    ];
    for (params, expected, calls) in rows {
        let host = StandInHost::plain();
        assert_eq!(tools_call(&host, params.clone().map(jv).as_ref()), expected, "{params:?}");
        assert_eq!(host.calls.into_inner(), calls, "{params:?}");
    }
}
