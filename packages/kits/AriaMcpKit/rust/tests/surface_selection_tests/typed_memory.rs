// codechi:test rit
//! Typed memory filing, search, get and help, and the provenance boundary on
//! search, get and synthesis.

use std::sync::Arc;

use aria_mcp::{dispatcher::Dispatcher, estate_registry::EstateRegistry};

use crate::dispatch_support::{tool_list, MonitoringProbe};

use super::contradictions_support::call;

fn seed_provenance_memory(
    registry: &EstateRegistry,
    content: &str,
    sensitivity: locus_kit::provenance::Sensitivity,
) -> String {
    use locus_kit::{
        drawer_operational::CaptureChannel, estate_types::LatticeAnchor,
        frames::CaptureFrame,
    };
    let mut frame = CaptureFrame::new(
        content,
        CaptureChannel::Typed,
        "q23-provenance",
        LatticeAnchor::udc("004"),
        "aria-v2-tests",
        "test-model-v1",
    );
    frame.subject = Some(content.to_owned());
    frame.provenance_sensitivity = sensitivity;
    // Impatient so the row is in the lexical index before the search runs:
    // a question draws its candidates from the lanes only, never from a
    // newest-saved slice, so an unindexed row is invisible to it.
    registry.coord.lock().unwrap()
        .capture_with_mode(&registry.default.handle, frame, 1_700_000_000_123, genius_locus_kit::WriteMode::Impatient)
        .expect("provenance fixture capture").id
}

#[test]
fn v2_files_searches_gets_and_explains_through_typed_handlers() {
    let probe = Arc::new(MonitoringProbe::enabled());
    let registry = EstateRegistry::new_inmemory();
    let estate = registry.default.clone();
    let dispatcher = Dispatcher::new(registry, "ARIA_MCP_Rust", "test", "test-serial", Some(probe));
    let filed_content = format!("ARIA v2 direct typed memory. {}", "🦀".repeat(513));
    let filed = call(&dispatcher, "moot_file_memory", serde_json::json!({
        "content":filed_content.clone(),
        "subject":"ARIA v2 direct typed memory.",
        "location":"typed-memory-tests"
    }));
    assert_eq!(filed["result"]["isError"], false, "{filed}");
    let memory_id = filed["result"]["structuredContent"]["data"]["memory_id"]
        .as_str().expect("file receipt memory UUID").to_owned();

    let fetched = call(&dispatcher, "moot_memory_get", serde_json::json!({
        "memory_id":memory_id, "depth":"full"
    }));
    assert_eq!(fetched["result"]["isError"], false, "{fetched}");
    assert_eq!(fetched["result"]["structuredContent"]["data"]["memories"][0]["content"], filed_content);

    // Filing returns before Corpus indexing; rank the settled corpus, not its pending frontier.
    estate.coord.lock().unwrap().await_encode_drain(&estate.handle).unwrap();
    let searched = call(&dispatcher, "moot_memory_search", serde_json::json!({"query":"direct typed memory","limit":5}));
    assert_eq!(searched["result"]["isError"], false, "{searched}");
    assert_eq!(searched["result"]["structuredContent"]["meta"]["effect"], "read");
    let excerpt = searched["result"]["structuredContent"]["data"]["results"][0]["excerpt"]
        .as_str().expect("authorized search excerpt");
    assert_eq!(excerpt.chars().count(), 512);
    assert!(excerpt.starts_with("ARIA v2 direct typed memory."));
    assert_eq!(searched["result"]["structuredContent"]["data"]["results"][0]["fetch"]["arguments"]["memory_id"], memory_id);
    let list = tool_list(&dispatcher);
    let search_descriptor = list["result"]["tools"].as_array().expect("tools list").iter()
        .find(|tool| tool["name"] == "moot_memory_search")
        .expect("selected memory search descriptor");
    assert_eq!(
        search_descriptor["outputSchema"]["properties"]["data"]["properties"]["results"]
            ["items"]["properties"]["excerpt"],
        serde_json::json!({"type":"string","maxLength":512}),
    );

    let dataset = call(&dispatcher, "moot_file_dataset", serde_json::json!({
        "name":"typed-dataset", "location":"typed-dataset-tests",
        "columns":[{"name":"score","type":"int"}],
        "rows":[{"score":7}]
    }));
    assert_eq!(dataset["result"]["isError"], false, "{dataset}");
    let dataset_id = dataset["result"]["structuredContent"]["data"]["dataset_id"]
        .as_str().expect("typed dataset UUID");
    let queried = call(&dispatcher, "moot_dataset_query", serde_json::json!({
        "dataset_id":dataset_id, "where":{"col":"score","op":"eq","val":7}
    }));
    assert_eq!(queried["result"]["isError"], false, "{queried}");
    assert_eq!(queried["result"]["structuredContent"]["tool"], "moot_dataset_query");
    assert_eq!(queried["result"]["structuredContent"]["data"]["rows"][0]["score"], 7);

    let help = call(&dispatcher, "moot_help", serde_json::json!({}));
    assert_eq!(help["result"]["isError"], false, "{help}");
    let data=&help["result"]["structuredContent"]["data"];
    let operations=data["operations"].as_array().unwrap();
    assert_eq!(operations.len(), 93);
    assert!(data["directory_records"].is_array());
    let keys=operations[0].as_object().unwrap().keys().cloned().collect::<std::collections::BTreeSet<_>>();
    assert_eq!(keys,["description","effect","id","input_schema","intents","name","output_schema"].into_iter().map(str::to_owned).collect());
    let one=call(&dispatcher,"moot_help",serde_json::json!({"tool":"moot_memory_get"}));
    assert_eq!(one["result"]["structuredContent"]["data"]["operation"]["name"],"moot_memory_get");
    assert!(one["result"]["structuredContent"]["data"]["operation"]["output_schema"].is_object());
    let unknown=call(&dispatcher,"moot_help",serde_json::json!({"tool":"not_a_real_operation"}));
    assert_eq!(unknown["result"]["isError"],true);
    assert_eq!(unknown["result"]["structuredContent"]["error"]["code"],"unknown_operation");
}

#[test]
fn v2_memory_search_and_get_exclude_provenance_sensitive_rows() {
    use locus_kit::provenance::Sensitivity;
    let registry = EstateRegistry::new_inmemory();
    let normal = seed_provenance_memory(&registry, "q23 boundary normal common-token", Sensitivity::Normal);
    let elevated = seed_provenance_memory(&registry, "q23 boundary elevated common-token", Sensitivity::Elevated);
    let restricted = seed_provenance_memory(&registry, "q23 boundary restricted common-token", Sensitivity::Restricted);
    let secret = seed_provenance_memory(&registry, "q23 boundary secret common-token", Sensitivity::Secret);
    let dispatcher = Dispatcher::new(registry, "ARIA_MCP_Rust", "test", "test-serial", None);

    let searched = call(&dispatcher, "moot_memory_search", serde_json::json!({
        "query":"q23 boundary common-token", "limit":10
    }));
    let ids = searched["result"]["structuredContent"]["data"]["results"].as_array().unwrap()
        .iter().filter_map(|row| row["memory_id"].as_str()).collect::<std::collections::BTreeSet<_>>();
    assert!(ids.contains(normal.as_str()));
    assert!(ids.contains(elevated.as_str()));
    assert!(!ids.contains(restricted.as_str()));
    assert!(!ids.contains(secret.as_str()));

    for id in [&restricted, &secret] {
        let fetched = call(&dispatcher, "moot_memory_get", serde_json::json!({"memory_id":id}));
        assert_eq!(fetched["result"]["isError"], true, "{fetched}");
        assert_eq!(fetched["result"]["structuredContent"]["error"]["code"], "memory_not_found");
    }

    let synthesized = call(&dispatcher, "moot_synthesize", serde_json::json!({
        "query":"q23 boundary common-token", "limit":10
    }));
    let data = &synthesized["result"]["structuredContent"]["data"];
    let rows = data["results"].as_array().expect("typed synthesis results");
    let ids = rows.iter().filter_map(|row| row["memory_id"].as_str())
        .collect::<std::collections::BTreeSet<_>>();
    assert!(ids.contains(normal.as_str()));
    assert!(ids.contains(elevated.as_str()));
    assert!(!ids.contains(restricted.as_str()));
    assert!(!ids.contains(secret.as_str()));
    // context is wired: every visible row must carry the drawer subject,
    // and it must not leak restricted or secret content tokens.
    for row in rows {
        let context = row["context"].as_str()
            .expect("every synthesis row must carry a non-null context field");
        assert!(!context.contains("restricted"),
            "context must not contain sensitive token 'restricted'; context: {context}");
        assert!(!context.contains("secret"),
            "context must not contain sensitive token 'secret'; context: {context}");
    }
    assert!(rows.iter().all(|row| row["excerpt"].as_str()
        .is_some_and(|excerpt| excerpt.chars().count() <= 512)));
    let summary = data["summary"].as_str().expect("typed synthesis summary");
    assert!(!summary.contains("restricted"));
    assert!(!summary.contains("secret"));
}
