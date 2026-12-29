// codechi:test rit
// ---------------------------------------------------------------------------
// Catalog: every argument must be declared in memory_search properties
// ---------------------------------------------------------------------------

#[test]
fn catalog_declares_all_nine_arguments() {
    let tools = aria_mcp::v2::catalog::selected_tools();
    let descriptor = tools
        .as_array()
        .unwrap()
        .iter()
        .find(|t| t["name"] == "moot_memory_search")
        .expect("moot_memory_search must be in the catalog");

    let props = &descriptor["inputSchema"]["properties"];
    for arg in &["filter", "wing", "media_type", "door", "scoring", "ordering", "frontier_k", "explain", "answer"] {
        assert!(
            !props[arg].is_null(),
            "catalog missing property: {arg}"
        );
    }

    // Type assertions for the typed fields.
    assert_eq!(props["frontier_k"]["type"], "integer",
        "frontier_k must be declared as integer in catalog");
    assert_eq!(props["explain"]["type"], "boolean",
        "explain must be declared as boolean in catalog");
    assert_eq!(props["answer"]["type"], "string",
        "answer must be declared as string in catalog");
}
