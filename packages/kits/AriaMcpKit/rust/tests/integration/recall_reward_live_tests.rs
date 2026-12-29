// codechi:test rit
use std::collections::BTreeMap;

use aria_mcp::estate_registry::EstateRegistry;
use serving_lib::JsonValue;

use crate::temp_sqlite_path::temp_sqlite_path;
use crate::test_support::SelectedV2Session;

#[test]
fn live_search_then_dereference_marks_traces_used() {
    if crate::reexec::run_in_child() {
        return;
    }

    let (_scratch, path) = temp_sqlite_path("b10a-get-reward");

    let session = SelectedV2Session::new(
        EstateRegistry::new_sqlite(&path, "test-owner").expect("new_sqlite must succeed"),
    );

    let drawer_id = {
        let a = args![
            "content" => "memory get reward wiring test",
            "subject" => "memory get reward wiring test",
            "location" => "get-reward-room"
        ];
        let result = session.call("moot_file_memory", &a).expect("moot_file_memory must succeed");
        let id = result["structuredContent"]["data"]["memory_id"]
            .as_str()
            .unwrap_or("")
            .to_owned();
        assert!(!id.is_empty(), "filed memory id must be non-empty; got: {result}");
        id
    };

    session
        .coord
        .lock()
        .unwrap()
        .await_encode_drain(&session.default.handle)
        .expect("await_encode_drain must succeed");

    let search_result = session.call("moot_memory_search", &args!["query" => "memory get reward"])
        .expect("moot_memory_search must succeed");
    let rows = search_result["structuredContent"]["data"]["results"]
        .as_array()
        .expect("selected-v2 search rows");
    assert!(
        rows.iter().any(|row| row["memory_id"] == drawer_id),
        "search must surface the filed drawer; got: {search_result}"
    );

    {
        let coord = session.coord.lock().unwrap();
        let trace_count = coord
            .count_recall_traces(&session.default.handle)
            .expect("count_recall_traces");
        assert!(
            trace_count > 0,
            "external search must write recall-trace rows; got count={trace_count}"
        );
    }

    let get_result = session.call("moot_memory_get", &args!["memory_id" => drawer_id.as_str()])
    .expect("moot_memory_get must succeed");
    let is_error = get_result["isError"].as_bool().unwrap_or(true);
    assert!(
        !is_error,
        "moot_memory_get must return a non-error result; got: {get_result}"
    );

    let probe_count = {
        let coord = session.coord.lock().unwrap();
        coord
            .mark_recall_used(
                &session.default.handle,
                &drawer_id,
                "2000-01-01T00:00:00Z",
                "3000-01-01T00:00:00Z",
            )
            .expect("probe mark_recall_used must not error")
    };
    assert_eq!(
        probe_count, 0,
        "moot_memory_get must mark the recalled row used (note_usage -> mark_recall_used) \
         before the probe; probe found {probe_count} rows still with used=false"
    );
}
