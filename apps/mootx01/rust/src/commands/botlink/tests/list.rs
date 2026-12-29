// codechi:test rit
use super::super::*;
use super::support::*;
use serde_json::Value;

// ── List: pagination ───────────────────────────────────────────────────────

#[test]
fn list_two_pages_via_cursor_combined() {
    // Page 1 returns nextCursor "page2"; page 2 has no cursor → combined.
    let mut call_count = 0usize;
    let mut transport = make_transport("http", None, move |frame, _| {
        call_count += 1;
        let frame_str = std::str::from_utf8(frame).unwrap();
        let v: Value = serde_json::from_str(frame_str).unwrap();
        let id = v["id"].as_i64().unwrap();
        if call_count == 1 {
            Ok(Some(serde_json::json!({
                "jsonrpc": "2.0", "id": id,
                "result": {"tools": [{"name": "tool_a"}], "nextCursor": "page2"}
            })))
        } else {
            Ok(Some(serde_json::json!({
                "jsonrpc": "2.0", "id": id,
                "result": {"tools": [{"name": "tool_b"}]}
            })))
        }
    });
    let outcome = list_engine(&mut transport);
    assert_eq!(outcome.code, 0);
    let stdout = outcome.stdout.unwrap();
    let tools = stdout["tools"].as_array().unwrap();
    assert_eq!(tools.len(), 2);
    assert_eq!(tools[0]["name"], "tool_a");
    assert_eq!(tools[1]["name"], "tool_b");
}

#[test]
fn list_empty_string_cursor_terminates() {
    let mut transport = make_transport("http", None, |_, _| {
        Ok(Some(serde_json::json!({
            "jsonrpc": "2.0", "id": 2,
            "result": {"tools": [{"name": "only"}], "nextCursor": ""}
        })))
    });
    let outcome = list_engine(&mut transport);
    assert_eq!(outcome.code, 0);
    assert_eq!(outcome.stdout.unwrap()["tools"].as_array().unwrap().len(), 1);
}

#[test]
fn list_65_cursored_pages_exits_1() {
    let mut transport = make_transport("http", None, |frame, _| {
        let v: Value = serde_json::from_slice(frame).unwrap();
        let id = v["id"].as_i64().unwrap();
        Ok(Some(serde_json::json!({
            "jsonrpc": "2.0", "id": id,
            "result": {"tools": [], "nextCursor": "loop"}
        })))
    });
    let outcome = list_engine(&mut transport);
    assert_eq!(outcome.code, 1);
    let msg = outcome.stdout.unwrap()["error"].as_str().unwrap().to_string();
    assert!(msg.contains("64 pages"), "error must mention 64 pages: {msg}");
}
