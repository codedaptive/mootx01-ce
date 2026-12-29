// codechi:test rit
//! The knowledge and journal operations are selected.

use std::sync::Arc;

use crate::dispatch_support::{v2_dispatcher, MonitoringProbe};

use super::contradictions_support::call;

#[test]
fn v2_knowledge_journal_is_selected_and_projects_optional_fact_source() {
    let dispatcher = v2_dispatcher(Arc::new(MonitoringProbe::enabled()));
    let filed = call(&dispatcher, "moot_file_fact", serde_json::json!({
        "subject": "selected knowledge subject", "predicate": "status", "object": "ready"
    }));
    assert_eq!(filed["result"]["isError"], false, "{filed}");
    assert_eq!(filed["result"]["structuredContent"]["meta"]["effect"], "write");
    assert!(filed["result"]["structuredContent"]["data"].get("source_memory_id").is_none());

    let searched = call(&dispatcher, "moot_fact_search", serde_json::json!({
        "subject": "selected knowledge subject"
    }));
    assert_eq!(searched["result"]["isError"], false, "{searched}");
    assert_eq!(searched["result"]["structuredContent"]["data"]["facts"].as_array().unwrap().len(), 1);

    let written = call(&dispatcher, "moot_write_journal", serde_json::json!({
        "content": "selected journal entry", "tags": "selected-v2"
    }));
    assert_eq!(written["result"]["isError"], false, "{written}");
    let read = call(&dispatcher, "moot_read_journal", serde_json::json!({}));
    assert_eq!(read["result"]["isError"], false, "{read}");
    assert!(read["result"]["structuredContent"]["data"]["entries"].as_array().unwrap()
        .iter().any(|entry| entry["entry"] == "selected journal entry"));
}
