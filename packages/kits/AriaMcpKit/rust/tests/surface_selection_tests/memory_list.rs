// codechi:test rit
//! `moot_memory_list`: foreign estates, cursors and the exportable filter.

use std::sync::Arc;

use crate::dispatch_support::{v2_dispatcher, MonitoringProbe};

use super::contradictions_support::call;

#[test]
fn memory_list_foreign_estate_is_invalid_argument() {
    let dispatcher = v2_dispatcher(Arc::new(MonitoringProbe::enabled()));
    let response = call(&dispatcher, "moot_memory_list", serde_json::json!({
        "wing": "Agentic Memory", "estate_id": "abcdefab-cdef-abcd-efab-cdefabcdefab"
    }));
    assert_eq!(response["result"]["isError"], true, "{response}");
    assert_eq!(response["result"]["structuredContent"]["error"], serde_json::json!({
        "code": "invalid_argument",
        "message": "The requested estate is not available to this caller.",
        "retryable": false
    }));
}

#[test]
fn v2_memory_list_is_selected_typed_and_keeps_its_cursor_between_calls() {
    let dispatcher = v2_dispatcher(Arc::new(MonitoringProbe::enabled()));
    for subject in ["selected memory list first", "selected memory list second"] {
        let filed = call(&dispatcher, "moot_file_memory", serde_json::json!({
            "content": subject,
            "subject": subject,
            "location": "selected-memory-list",
            "wing": "Agentic Memory",
            "exportability": "public"
        }));
        assert_eq!(filed["result"]["isError"], false, "{filed}");
    }

    let first = call(&dispatcher, "moot_memory_list", serde_json::json!({
        "wing": "Agentic Memory", "limit": 1
    }));
    assert_eq!(first["result"]["isError"], false, "{first}");
    assert_eq!(first["result"]["structuredContent"]["meta"]["effect"], "read");
    assert_eq!(first["result"]["structuredContent"]["data"]["memories"].as_array().unwrap().len(), 1);
    assert_eq!(first["result"]["structuredContent"]["data"]["memories"][0]["fetch"]["tool"], "moot_memory_get");
    let cursor = first["result"]["structuredContent"]["data"]["next_cursor"].as_str()
        .expect("selected surface must retain an opaque cursor").to_owned();

    let second = call(&dispatcher, "moot_memory_list", serde_json::json!({
        "wing": "Agentic Memory", "limit": 1, "cursor": cursor
    }));
    assert_eq!(second["result"]["isError"], false, "{second}");
    assert_eq!(second["result"]["structuredContent"]["data"]["memories"].as_array().unwrap().len(), 1);
    assert_eq!(second["result"]["structuredContent"]["data"]["revision"], first["result"]["structuredContent"]["data"]["revision"]);

    let rejected_estate = call(&dispatcher, "moot_memory_list", serde_json::json!({
        "wing": "Agentic Memory", "estate_id": "aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaaa"
    }));
    assert_eq!(rejected_estate["result"]["structuredContent"]["error"]["code"], "invalid_argument");

    let invalid_filter = call(&dispatcher, "moot_memory_list", serde_json::json!({
        "wing": "Agentic Memory", "filter": "all"
    }));
    assert_eq!(invalid_filter["error"]["code"], -32602);
    assert_eq!(invalid_filter["error"]["message"], "Argument 'filter' must be 'missing_subject' or 'exportable' when supplied.");
    assert_eq!(invalid_filter["error"]["data"]["code"], "invalid_argument");
    // The wire sorts data.allowed at emission, so exportable precedes missing_subject.
    assert_eq!(invalid_filter["error"]["data"]["allowed"], serde_json::json!(["exportable", "missing_subject"]));
    assert_eq!(invalid_filter["error"]["data"]["correction"], "use 'missing_subject' or 'exportable' as the filter value");
}

#[test]
fn v2_memory_list_exportable_filter_lists_only_public_memories_and_pages_on_its_own_cursor() {
    let dispatcher = v2_dispatcher(Arc::new(MonitoringProbe::enabled()));
    let mut public_ids = Vec::new();
    let mut private_id = String::new();
    for (subject, exportability) in [
        ("exportable first", "public"),
        ("exportable private", "private"),
        ("exportable second", "public"),
        ("exportable third", "public"),
    ] {
        let filed = call(&dispatcher, "moot_file_memory", serde_json::json!({
            "content": subject,
            "subject": subject,
            "location": "exportable-filter",
            "wing": "Agentic Memory",
            "exportability": exportability
        }));
        assert_eq!(filed["result"]["isError"], false, "{filed}");
        let memory_id = filed["result"]["structuredContent"]["data"]["memory_id"].as_str().unwrap().to_owned();
        if exportability == "public" {
            public_ids.push(memory_id);
        } else {
            private_id = memory_id;
        }
    }
    public_ids.sort();
    let listed_ids = |response: &serde_json::Value| -> Vec<String> {
        response["result"]["structuredContent"]["data"]["memories"].as_array().unwrap()
            .iter()
            .map(|memory| memory["memory_id"].as_str().unwrap().to_owned())
            .collect()
    };

    // Control: the unfiltered list keeps the private memory, so the filter is what removes it.
    let unfiltered = call(&dispatcher, "moot_memory_list", serde_json::json!({
        "wing": "Agentic Memory", "limit": 200
    }));
    assert_eq!(unfiltered["result"]["isError"], false, "{unfiltered}");
    assert!(listed_ids(&unfiltered).contains(&private_id), "{unfiltered}");

    let exportable = call(&dispatcher, "moot_memory_list", serde_json::json!({
        "wing": "Agentic Memory", "limit": 200, "filter": "exportable"
    }));
    assert_eq!(exportable["result"]["isError"], false, "{exportable}");
    let mut exportable_ids = listed_ids(&exportable);
    exportable_ids.sort();
    assert_eq!(exportable_ids, public_ids);

    // Paging one at a time walks exactly the public memories and never the private one.
    let mut paged = Vec::new();
    let mut cursor: Option<String> = None;
    let mut finished = false;
    for _ in 0..=public_ids.len() {
        let mut arguments = serde_json::json!({"wing": "Agentic Memory", "limit": 1, "filter": "exportable"});
        if let Some(opaque) = &cursor {
            arguments["cursor"] = serde_json::json!(opaque);
        }
        let page = call(&dispatcher, "moot_memory_list", arguments);
        assert_eq!(page["result"]["isError"], false, "{page}");
        paged.extend(listed_ids(&page));
        match page["result"]["structuredContent"]["data"]["next_cursor"].as_str() {
            Some(next) => cursor = Some(next.to_owned()),
            None => {
                finished = true;
                break;
            }
        }
    }
    assert!(finished, "exportable paging must end within the public memory count: {paged:?}");
    paged.sort();
    assert_eq!(paged, public_ids);
    assert!(!paged.contains(&private_id));

    // A cursor minted under the exportable scope is bound to it: replaying it unfiltered is refused.
    let first = call(&dispatcher, "moot_memory_list", serde_json::json!({
        "wing": "Agentic Memory", "limit": 1, "filter": "exportable"
    }));
    let scoped_cursor = first["result"]["structuredContent"]["data"]["next_cursor"].as_str()
        .expect("exportable list with three public memories must return a cursor").to_owned();
    let mismatched = call(&dispatcher, "moot_memory_list", serde_json::json!({
        "wing": "Agentic Memory", "limit": 1, "cursor": scoped_cursor
    }));
    assert_eq!(mismatched["result"]["structuredContent"]["error"]["code"], "cursor_mismatch", "{mismatched}");
}
