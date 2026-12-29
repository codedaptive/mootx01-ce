// codechi:test zut
use serde_json::json;

use super::tools_call_frame;

#[test]
fn tools_call_frame_names_moot_tool_with_id_two_and_arguments() {
    let rows = [
        ("fact_search", json!({"query": "harbour"}), "moot_fact_search"),
        ("dream", json!({}), "moot_dream"),
    ];
    for (verb, arguments, expected_name) in rows {
        let frame: serde_json::Value = serde_json::from_str(&tools_call_frame(verb, &arguments))
            .unwrap_or_else(|e| panic!("row verb={verb}: frame is not JSON: {e}"));
        assert_eq!(frame["method"], json!("tools/call"), "row verb={verb}: method");
        assert_eq!(frame["params"]["name"], json!(expected_name), "row verb={verb}: params.name");
        assert_eq!(frame["id"], json!(2), "row verb={verb}: id");
        assert_eq!(frame["params"]["arguments"], arguments, "row verb={verb}: params.arguments");
    }
}
