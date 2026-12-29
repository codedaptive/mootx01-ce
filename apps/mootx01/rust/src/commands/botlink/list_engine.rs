use serde_json::Value;

use super::{build_frame, Outcome, Transport};

/// Iteration cap for `list` cursor-following. tools/list pages are
/// server-controlled; a misbehaving server that loops cursors forever must not
/// hang the one-shot process. 64 pages × any sane page size covers every real
/// surface by orders of magnitude.
const MAX_LIST_PAGES: usize = 64;

/// `list`: emit the MCP tools/list RESULT OBJECT — `{"tools":[…]}`.
/// Follows `nextCursor` internally and prints ONE combined array; the caller
/// never loops.
pub fn list_engine(transport: &mut Transport) -> Outcome {
    let mut tools: Vec<Value> = Vec::new();
    let mut cursor: Option<String> = None;
    let mut request_id: i64 = 2;

    for _ in 0..MAX_LIST_PAGES {
        let params = if let Some(c) = &cursor {
            serde_json::json!({"cursor": c})
        } else {
            serde_json::json!({})
        };
        let frame = build_frame(request_id, "tools/list", &params);
        let expect_id = Value::Number(request_id.into());
        let obj = match (transport.send)(frame.as_bytes(), Some(&expect_id)) {
            Err(e) => return Outcome::failure(&e),
            Ok(None) => return Outcome::failure("no response received"),
            Ok(Some(o)) => o,
        };
        if let Some(err) = obj.get("error") {
            return Outcome::failure(&format!("tool error: {err}"));
        }
        let result = match obj.get("result").and_then(|v| if v.is_object() { Some(v) } else { None }) {
            None => return Outcome::failure("no result field in tools/list response"),
            Some(r) => r,
        };
        if let Some(page) = result.get("tools").and_then(|t| t.as_array()) {
            tools.extend(page.iter().cloned());
        }
        let next = result.get("nextCursor").and_then(|v| v.as_str()).map(str::to_string);
        // Absent nextCursor OR empty-string nextCursor terminates the loop.
        if next.as_deref().map(|s| s.is_empty()).unwrap_or(true) {
            return Outcome::ok(serde_json::json!({"tools": tools}));
        }
        cursor = next;
        request_id += 1;
    }
    Outcome::failure(&format!("tools/list did not terminate within {MAX_LIST_PAGES} pages"))
}
