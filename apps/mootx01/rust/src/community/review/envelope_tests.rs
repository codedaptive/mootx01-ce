// codechi:test zut
use super::envelope;
use serde_json::json;

#[test]
fn envelope_has_sorted_slash_escaped_text_and_structured_content() {
    assert_eq!(envelope(json!({"z":"a/b", "a":1})), json!({
        "content":[{"type":"text", "text":"{\"a\":1,\"z\":\"a\\/b\"}"}],
        "structuredContent":{"a":1,"z":"a/b"}
    }));
}
