// codechi:test zut
use super::foreground_ticket_due::foreground_ticket_due;
use serving_lib::JsonValue;

#[test]
fn tools_call_holds_gate() {
    let memory = JsonValue::try_from(serde_json::json!({"name": "moot_memory_search"})).unwrap();
    let fact = JsonValue::try_from(serde_json::json!({"name": "moot_fact_search"})).unwrap();
    let no_name = JsonValue::try_from(serde_json::json!({})).unwrap();
    let rows = [
        ("tools/call", Some(&memory), true),
        ("tools/call", Some(&fact), true),
        ("tools/call", None, true),
        ("tools/call", Some(&no_name), true),
        ("initialize", None, false),
        ("ping", None, false),
        ("tools/list", None, false),
    ];
    for (method, params, expected) in rows {
        assert_eq!(foreground_ticket_due(method, params), expected, "{method} {params:?}");
    }
}

#[test]
fn requested_duty_runs_hold_no_ticket() {
    for name in ["moot_dream", "moot_reindex"] {
        let params = JsonValue::try_from(serde_json::json!({ "name": name })).unwrap();
        assert!(!foreground_ticket_due("tools/call", Some(&params)), "{name}");
    }
}
