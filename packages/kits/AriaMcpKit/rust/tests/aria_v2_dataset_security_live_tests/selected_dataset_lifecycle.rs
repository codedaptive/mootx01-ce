// codechi:test rit
use std::collections::BTreeMap;

use crate::scratch::ScratchDir;
use crate::test_support::SelectedV2Session;

use aria_mcp::estate_registry::EstateRegistry;
use serving_lib::JsonValue;

use super::support::args;

fn file_inline_fruit_dataset(session: &SelectedV2Session) -> serde_json::Value {
    session.call("moot_file_dataset", &args![
        "name" => "selected-fruit-scores",
        "location" => "selected/dataset-tests",
        "columns" => serde_json::json!([
            {"name":"label", "type":"text"},
            {"name":"score", "type":"int"}
        ]),
        "rows" => serde_json::json!([
            {"label":"apple", "score":95},
            {"label":"banana", "score":80},
            {"label":"cherry", "score":72}
        ])
    ]).expect("selected dataset filing must render a receipt")
}

#[test]
fn selected_dataset_files_queries_stats_and_refuses_a_withdrawn_handle() {
    let session = SelectedV2Session::new(EstateRegistry::new_inmemory_bare());
    let filed = file_inline_fruit_dataset(&session);
    assert_eq!(filed["isError"], false, "dataset filing must succeed: {filed}");
    let data = &filed["structuredContent"]["data"];
    let dataset_id = data["dataset_id"].as_str().expect("dataset id");
    let handle_id = data["handle_memory_id"].as_str().expect("dataset handle id");
    assert_eq!(data["rows"], 3);

    let query = session.call("moot_dataset_query", &args![
        "dataset_id" => dataset_id,
        "where" => serde_json::json!({"col":"score", "op":"gte", "val":80}),
        "order_by" => serde_json::json!([{"col":"score", "dir":"desc"}])
    ]).expect("selected query must render a receipt");
    assert_eq!(query["isError"], false, "dataset query must succeed: {query}");
    assert_eq!(query["structuredContent"]["data"]["rows_returned"], 2);
    assert_eq!(query["structuredContent"]["data"]["rows"][0]["label"], "apple");

    let stats = session.call("moot_dataset_stats", &args!["dataset_id" => dataset_id])
        .expect("selected stats must render a receipt");
    assert_eq!(stats["isError"], false, "dataset stats must succeed: {stats}");
    assert_eq!(stats["structuredContent"]["data"]["stats"]["score"]["count"], 3);

    let withdrawn = session.call("moot_withdraw_memory", &args!["memory_id" => handle_id])
        .expect("selected withdraw must render a receipt");
    assert_eq!(withdrawn["isError"], false, "dataset handle withdraw must succeed: {withdrawn}");
    for tool in ["moot_dataset_query", "moot_dataset_stats"] {
        let refused = session.call(tool, &args!["dataset_id" => dataset_id])
            .expect("withdrawn dataset must render a v2 tool refusal");
        assert_eq!(refused["isError"], true, "withdrawn dataset {tool} must refuse: {refused}");
    }
}

#[test]
fn selected_dataset_rejects_invalid_schema_predicates_and_csv_inputs_without_writes() {
    let scratch = ScratchDir::new("aria-v2-dataset-csv");
    let session = SelectedV2Session::new(EstateRegistry::new_inmemory_bare());
    let before = session.coord.lock().unwrap().all_drawers(&session.default.handle)
        .expect("baseline drawers").len();
    for column in ["name; DROP TABLE x --", "1bad", "bad-col"] {
        let refused = session.call("moot_file_dataset", &args![
            "name" => "invalid-selected-dataset",
            "location" => "selected/dataset-tests",
            "columns" => serde_json::json!([{"name":column, "type":"text"}]),
            "rows" => serde_json::json!([{"value":"value"}])
        ]).expect("validation refusal must render a tool envelope");
        assert_eq!(refused["isError"], true, "invalid column {column:?} must refuse: {refused}");
    }
    for csv_path in [scratch.path().display().to_string(),
        scratch.join("missing-selected.csv").display().to_string()] {
        let refused = session.call("moot_file_dataset", &args![
            "name" => "invalid-selected-csv", "location" => "selected/dataset-tests", "csv_path" => csv_path
        ]).expect("csv refusal must render a tool envelope");
        assert_eq!(refused["isError"], true, "directory or missing CSV must refuse: {refused}");
    }
    let after = session.coord.lock().unwrap().all_drawers(&session.default.handle)
        .expect("post-refusal drawers").len();
    assert_eq!(after, before, "refused selected dataset calls must not create handles");

    let filed = file_inline_fruit_dataset(&session);
    let dataset_id = filed["structuredContent"]["data"]["dataset_id"].as_str().expect("dataset id");
    for invalid_arguments in [
        args!["dataset_id" => dataset_id, "where" => serde_json::json!({"col":"score; DROP TABLE x", "op":"eq", "val":1})],
        args!["dataset_id" => dataset_id, "order_by" => serde_json::json!([{"col":"score; DROP TABLE x", "dir":"asc"}])],
    ] {
        let refused = session.call("moot_dataset_query", &invalid_arguments)
            .expect("invalid selected predicate must render a tool envelope");
        assert_eq!(refused["isError"], true, "invalid selected predicate must refuse: {refused}");
    }
}
