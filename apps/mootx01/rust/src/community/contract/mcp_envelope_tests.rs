// codechi:test zut
use crate::community::contract::mcp_envelope;
use serde_json::{json, Map, Value};

#[test]
fn mcp_envelope_has_sorted_slash_escaped_text_and_structured_content() {
    let mut state = Map::new();
    state.insert("z".into(), Value::from("a/b"));
    state.insert("a".into(), Value::from(1));
    assert_eq!(mcp_envelope(state), json!({
        "content":[{"type":"text", "text":"{\"a\":1,\"z\":\"a\\/b\"}"}],
        "structuredContent":{"a":1,"z":"a/b"}
    }));
}
