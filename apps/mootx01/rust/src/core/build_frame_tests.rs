// codechi:test zut
use serde_json::json;

use super::build_frame;

#[test]
fn build_frame_encodes_jsonrpc_id_method_params_in_order() {
    let rows = [
        (
            2,
            "tools/call",
            json!({"name": "moot_x"}),
            r#"{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"moot_x"}}"#,
        ),
        (
            1,
            "initialize",
            json!({"protocolVersion": "2024-11-05", "capabilities": {}}),
            r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"capabilities":{},"protocolVersion":"2024-11-05"}}"#,
        ),
        (
            7,
            "tools/call",
            json!({"name": "moot_file_memory", "arguments": {"subject": "s", "content": "c", "kind": "k"}}),
            r#"{"jsonrpc":"2.0","id":7,"method":"tools/call","params":{"arguments":{"content":"c","kind":"k","subject":"s"},"name":"moot_file_memory"}}"#,
        ),
    ];
    for (id, method, params, expected) in rows {
        assert_eq!(build_frame(id, method, &params), expected, "row id={id} method={method}");
    }
}
