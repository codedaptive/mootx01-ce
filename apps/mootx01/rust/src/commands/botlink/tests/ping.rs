// codechi:test zit
use super::super::*;
use super::support::*;
use serde_json::Value;

// ── Ping happy path via stub ───────────────────────────────────────────────

#[test]
fn ping_happy_path_sorted_keys_and_advisory_lines() {
    // Multi-line pong: head + advisory lines. Advisory must go to stderr,
    // NOT appear in stdout JSON.
    let pong_text = "pong: estate MyEstate [abc-123] is live — build 1.2.3\nversion_skew: minor\nupdate_available: 1.3.0";
    let resp = serde_json::json!({
        "jsonrpc": "2.0", "id": 2,
        "result": {
            "content": [{"type": "text", "text": pong_text}],
            "isError": false
        }
    });
    let mut transport = make_transport("http", Some("http://127.0.0.1:9999".into()), {
        let resp = resp.clone();
        move |_, _| Ok(Some(resp.clone()))
    });
    let outcome = ping_engine(&mut transport);
    assert_eq!(outcome.code, 0);
    let stdout_str = serialize_stdout(outcome.stdout.as_ref().unwrap());
    // Assert the exact serialized string (sorted keys).
    assert_eq!(
        stdout_str,
        r#"{"build":"1.2.3","endpoint":"http://127.0.0.1:9999","estate":"MyEstate","estateId":"abc-123","ok":true,"transport":"http"}"#
    );
}

#[test]
fn ping_head_line_only_no_advisories_field() {
    let pong_text = "pong: estate Sol [id-1] is live — build 2.0\nextra advisory line";
    let v = parse_pong(pong_text);
    assert_eq!(v.estate.as_deref(), Some("Sol"));
    assert_eq!(v.estate_id.as_deref(), Some("id-1"));
    assert_eq!(v.build.as_deref(), Some("2.0"));
    assert_eq!(v.advisories, vec!["extra advisory line"]);
}

#[test]
fn ping_bracketless_head_yields_no_estate_no_id() {
    // A head without brackets must not extract estate or estateId: both
    // fields sit inside one `open < close` bracket guard, so a bracketless
    // head yields estate=None AND estateId=None. Without that guard the
    // garbage string " Foo is live — build 2.0" would become the estate name.
    let v = parse_pong("pong: estate Foo is live — build 2.0");
    assert!(v.estate.is_none(), "no brackets → estate must be None");
    assert!(v.estate_id.is_none(), "no brackets → estate_id must be None");
    assert_eq!(v.build.as_deref(), Some("2.0"));
}

#[test]
fn ping_empty_bracket_id_yields_estate_and_build_no_id() {
    // An EMPTY bracket pair "[]" fills estate and build but omits estateId:
    // each field is guarded independently inside the bracket branch
    // (`if !id.isEmpty`), so the name beside an empty id still parses.
    let v = parse_pong("pong: estate Foo [] is live — build 2.0");
    assert_eq!(v.estate.as_deref(), Some("Foo"), "estate must survive an empty id");
    assert!(v.estate_id.is_none(), "empty [] → estateId must be None");
    assert_eq!(v.build.as_deref(), Some("2.0"));
}

#[test]
fn ping_is_error_true_returns_raw_result_exit_2() {
    // isError:true ping → raw result object, exit 2.
    let result_obj = serde_json::json!({"isError": true, "content": [{"type":"text","text":"estate quiesced"}]});
    let resp = serde_json::json!({
        "jsonrpc": "2.0", "id": 2,
        "result": result_obj
    });
    let mut transport = make_transport("http", Some("http://127.0.0.1:0".into()), {
        let resp = resp.clone();
        move |_, _| Ok(Some(resp.clone()))
    });
    let outcome = ping_engine(&mut transport);
    assert_eq!(outcome.code, TOOL_ERROR);
    // stdout is the RAW result object, not ok:false shape.
    let stdout = outcome.stdout.unwrap();
    assert_eq!(stdout["isError"], Value::Bool(true));
    assert!(stdout.get("ok").is_none(), "ok:false shape must NOT appear for isError ping");
}

// ── Empty estate name is omitted from stdout JSON ───────────────────

#[test]
fn g7_empty_estate_name_omitted() {
    // Only an empty name separates an omitted "estate" key from one emitted
    // as "": named estates produce the same output either way. Unfillable
    // fields are omitted entirely, so the key set must be exactly
    // {build, endpoint, estateId, ok, transport}, with NO "estate" key.
    // The pong head below is verbatim from a live daemon run; the double
    // space makes the name the empty string.
    //   "pong: estate  [797B75F6-9685-4050-90B7-8A10085CA456] is live — build 20260812180424/6bae5a30"
    let pong_text = "pong: estate  [797B75F6-9685-4050-90B7-8A10085CA456] is live \u{2014} build 20260812180424/6bae5a30";
    let resp = serde_json::json!({
        "jsonrpc": "2.0", "id": 2,
        "result": {
            "content": [{"type": "text", "text": pong_text}],
            "isError": false
        }
    });
    let mut transport = make_transport("http", Some("http://127.0.0.1:4242".into()), {
        let resp = resp.clone();
        move |_, _| Ok(Some(resp.clone()))
    });
    let outcome = ping_engine(&mut transport);
    assert_eq!(outcome.code, 0);
    let stdout_str = serialize_stdout(outcome.stdout.as_ref().unwrap());
    // Exact byte comparison: "estate" key must be absent; key set is
    // {build, endpoint, estateId, ok, transport} in sorted order.
    assert_eq!(
        stdout_str,
        r#"{"build":"20260812180424/6bae5a30","endpoint":"http://127.0.0.1:4242","estateId":"797B75F6-9685-4050-90B7-8A10085CA456","ok":true,"transport":"http"}"#
    );
}
