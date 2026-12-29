// codechi:test rit
use super::tool_list::tool_list;
use serde_json::json;

#[test]
fn tool_list_projects_the_capture_schema() {
    let tools = tool_list();
    assert_eq!(tools.len(), 28);
    let vectors: serde_json::Value = serde_json::from_str(include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/../Tests/Conformance/first_party_provider_v1_vectors.json"))).unwrap();
    let mut operations: Vec<_> = vectors["operations"].as_array().unwrap().iter().collect();
    operations.sort_by_key(|operation| operation["name"].as_str().unwrap());
    for (tool, operation) in tools.iter().zip(operations) {
        assert_eq!(tool["name"], operation["name"]);
        let annotations = if operation["effect"] == "read" {
            json!({"readOnlyHint":true,"destructiveHint":false,"openWorldHint":false})
        } else {
            json!({"readOnlyHint":false,"destructiveHint":true,"openWorldHint":false})
        };
        assert_eq!(tool["annotations"], annotations);
    }
    let capture = tools.iter().find(|tool| tool["name"] == "moot_file_memory").unwrap();
    assert_eq!(capture["inputSchema"]["required"], json!(["content", "subject", "location"]));
    assert_eq!(capture["outputSchema"]["properties"]["surface_version"]["const"], "v2");
}
