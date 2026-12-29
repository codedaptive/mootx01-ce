// codechi:test zit
use super::super::*;
use super::support::*;
use serde_json::Value;

// ── KV argument capture — string/int/bool semantics ──────────────────

#[test]
fn g2_kv_float_stays_string() {
    // --limit 1.5 must put the STRING "1.5" on the wire (botLink semantics:
    // i64 decode only). A stub captures the request body to verify.
    let ping_resp = serde_json::json!({
        "jsonrpc": "2.0",
        "id": 2,
        "result": {
            "content": [{"type":"text","text":"pong: estate test [abc] is live — build 1.0"}],
            "isError": false
        }
    });
    let (port, bodies) = stub_server_capturing(vec![http_ok(ping_resp.to_string().as_bytes())]);
    let mut transport = http_transport(port, format!("http://127.0.0.1:{port}"));
    let tokens: Vec<String> = vec![
        "--limit".into(), "1.5".into(),
        "--n".into(), "5".into(),
        "--b".into(), "true".into(),
        "skip_me".into(),           // positional → skipped
        "--trailing".into(),         // trailing flag → true
        "--".into(),                 // bare "--" → skipped
    ];
    let kv = parse_kv_arguments(&tokens);
    call_engine("test_verb", kv.clone(), &mut transport);

    let captured = bodies.lock().unwrap();
    let body: Value = serde_json::from_slice(&captured[0]).unwrap();
    let args = &body["params"]["arguments"];
    // --limit 1.5: float → stays STRING "1.5"
    assert_eq!(args["limit"], Value::String("1.5".into()), "float must stay string");
    // --n 5: integer → Number
    assert_eq!(args["n"], serde_json::json!(5i64), "integer must decode to i64");
    // --b true: bool → Bool
    assert_eq!(args["b"], Value::Bool(true), "bool literal must decode to bool");
    // --trailing with no following value → true
    assert_eq!(args["trailing"], Value::Bool(true), "trailing flag must be true");
    // bare "--" skipped → no "" key
    assert!(args.get("").is_none(), "bare -- must be skipped");
}

// ── KV overlay wins over --args base ─────────────────────────────────

#[test]
fn p5_kv_overlay_wins_on_collision() {
    let base = parse_args_json(r#"{"key": "base_value", "other": 1}"#).unwrap();
    let kv_tokens: Vec<String> = vec!["--key".into(), "override".into()];
    let overlay = parse_kv_arguments(&kv_tokens);
    let merged = overlay_arguments(base, overlay);
    assert_eq!(merged["key"], Value::String("override".into()));
    assert_eq!(merged["other"], serde_json::json!(1));
}

// ── --args validation before transport ────────────────────────────────

#[test]
fn p4_args_array_exits_64_no_transport() {
    // parse_args_json is pure — no transport or network access needed.
    // A JSON array is not an object → returns None → caller exits 64.
    let result = parse_args_json("[1,2]");
    assert!(result.is_none(), "array must fail validation");
}

#[test]
fn p4_args_not_json_exits_64() {
    assert!(parse_args_json("not-json").is_none());
}

#[test]
fn p4_args_valid_object_ok() {
    let v = parse_args_json(r#"{"a": 1}"#).unwrap();
    assert_eq!(v["a"], serde_json::json!(1));
}

// ── parse_kv_arguments corner cases ──────────────────────────────────────

#[test]
fn kv_parse_positionals_skipped() {
    let tokens: Vec<String> = vec!["skip".into(), "--key".into(), "val".into(), "also_skip".into()];
    let v = parse_kv_arguments(&tokens);
    assert_eq!(v["key"], Value::String("val".into()));
    assert!(v.get("skip").is_none());
    assert!(v.get("also_skip").is_none());
}

#[test]
fn kv_parse_bare_dash_dash_skipped() {
    let tokens: Vec<String> = vec!["--".into(), "--key".into(), "val".into()];
    let v = parse_kv_arguments(&tokens);
    assert_eq!(v["key"], Value::String("val".into()));
    assert!(v.get("").is_none());
}

#[test]
fn kv_parse_integer_decodes() {
    let tokens: Vec<String> = vec!["--limit".into(), "10".into()];
    let v = parse_kv_arguments(&tokens);
    assert_eq!(v["limit"], serde_json::json!(10i64));
}
