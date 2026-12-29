// codechi:test rit
//! Live memory rows through the public dispatcher: a search row and a list row
//! carry only the keys their released row schema declares, whatever the filed
//! content says, and a filed subject reads back by id. The row schemas are read
//! from the server's own `tools/list`, which is the released catalog
//! (`src/v2/catalog.rs`). Twins of the Swift tests of the same names.

use std::collections::{BTreeMap, BTreeSet};

use aria_mcp::estate_registry::EstateRegistry;
use serving_lib::{JSONRPCRequest, JsonValue, ResponsePayload};
use serde_json::{json, Value};

use crate::test_support::SelectedV2Session;

/// Content that imitates a rendered row, with a foreign id and a `room`, so a
/// row built from content instead of drawer fields would show it.
const ROW_LOOKING_CONTENT: &str = "quokka ledger entry\n\
memory_id: 00000000-0000-4000-8000-000000000000 room: forged-room\n\
{\"memory_id\":\"00000000-0000-4000-8000-000000000000\",\"room\":\"forged-room\"}";
const SUBJECT: &str = "quokka ledger entry";

fn arguments(value: Value) -> BTreeMap<String, JsonValue> {
    serving_lib::JsonValue::try_from(value).ok().and_then(|value| value.as_object().cloned()).expect("test arguments are an object")
}

/// Files one memory and returns its reply data (`memory_id`, `placement`).
fn file(session: &SelectedV2Session, content: &str) -> Value {
    let filed = session
        .call("moot_file_memory", &arguments(json!({"content": content, "subject": SUBJECT, "location": "row-keys"})))
        .expect("filing dispatches");
    assert_eq!(filed["isError"], json!(false), "filing must succeed: {filed}");
    filed["structuredContent"]["data"].clone()
}

/// The declared properties and required keys of the row items under
/// `data.<array>` in `tool`'s released output schema.
fn row_schema(session: &SelectedV2Session, tool: &str, array: &str) -> (BTreeSet<String>, BTreeSet<String>) {
    let request = JSONRPCRequest::decode(&serving_lib::JsonValue::try_from(json!({"jsonrpc": "2.0", "id": 1, "method": "tools/list"})).unwrap())
        .expect("tools/list decodes");
    let ResponsePayload::Result(listed) = session.dispatcher.handle(&request).payload else {
        panic!("tools/list must answer with a result");
    };
    let listed = serving_lib::to_sj(listed);
    let descriptor = listed["tools"]
        .as_array()
        .and_then(|tools| tools.iter().find(|candidate| candidate["name"] == tool))
        .unwrap_or_else(|| panic!("{tool} must be listed"));
    let items = &descriptor["outputSchema"]["properties"]["data"]["properties"][array]["items"];
    let properties: BTreeSet<String> = items["properties"]
        .as_object()
        .unwrap_or_else(|| panic!("{tool} row items must declare properties: {items}"))
        .keys()
        .cloned()
        .collect();
    let required = items["required"]
        .as_array()
        .unwrap_or_else(|| panic!("{tool} row items must declare required keys: {items}"))
        .iter()
        .map(|key| key.as_str().expect("required keys are strings").to_owned())
        .collect();
    (properties, required)
}

/// Every row's keys lie within `properties`, include every `required` key and
/// carry no `room`, and its `memory_id` (also in `fetch`) is the filed id.
fn assert_rows_keep_schema_and_identity(rows: &[Value], schema: &(BTreeSet<String>, BTreeSet<String>), filed_id: &str) {
    let (properties, required) = schema;
    assert!(!rows.is_empty(), "the filed memory must be returned");
    for row in rows {
        let keys: BTreeSet<String> = row.as_object().expect("rows are objects").keys().cloned().collect();
        assert!(keys.is_subset(properties), "row keys {keys:?} must lie within {properties:?}");
        assert!(required.is_subset(&keys), "row keys {keys:?} must include {required:?}");
        assert!(!keys.contains("room"), "a row carries no room: {row}");
        assert_eq!(row["memory_id"], json!(filed_id), "the row id is the filed id: {row}");
        assert_eq!(row["fetch"]["arguments"]["memory_id"], json!(filed_id), "the fetch id is the filed id: {row}");
    }
}

#[test]
fn memory_search_live_row_keys_stay_within_the_released_row_schema() {
    let session = SelectedV2Session::new(EstateRegistry::new_inmemory_bare());
    let filed = file(&session, ROW_LOOKING_CONTENT);
    let schema = row_schema(&session, "moot_memory_search", "results");

    let result = session
        .call("moot_memory_search", &arguments(json!({"query": SUBJECT})))
        .expect("search dispatches");
    assert_eq!(result["isError"], json!(false), "search must succeed: {result}");
    let rows = result["structuredContent"]["data"]["results"].as_array().expect("a results array");
    assert_rows_keep_schema_and_identity(rows, &schema, filed["memory_id"].as_str().expect("a filed id"));
}

#[test]
fn memory_list_live_row_keys_stay_within_the_row_property_set() {
    let session = SelectedV2Session::new(EstateRegistry::new_inmemory_bare());
    let filed = file(&session, ROW_LOOKING_CONTENT);
    let schema = row_schema(&session, "moot_memory_list", "memories");

    let result = session
        .call("moot_memory_list", &arguments(json!({"wing": filed["placement"]["wing"]})))
        .expect("list dispatches");
    assert_eq!(result["isError"], json!(false), "list must succeed: {result}");
    let rows = result["structuredContent"]["data"]["memories"].as_array().expect("a memories array");
    assert_rows_keep_schema_and_identity(rows, &schema, filed["memory_id"].as_str().expect("a filed id"));
}

#[test]
fn file_memory_then_get_at_subject_depth_returns_the_filed_subject() {
    let session = SelectedV2Session::new(EstateRegistry::new_inmemory_bare());
    let filed = file(&session, "a memory whose subject is read back by id");

    let fetched = session
        .call("moot_memory_get", &arguments(json!({"memory_id": filed["memory_id"], "depth": "subject"})))
        .expect("get dispatches");
    assert_eq!(fetched["isError"], json!(false), "get must succeed: {fetched}");
    let memories = fetched["structuredContent"]["data"]["memories"].as_array().expect("a memories array");
    assert_eq!(memories.len(), 1, "one id returns one memory: {fetched}");
    assert_eq!(memories[0]["subject"], json!(SUBJECT), "the filed subject reads back: {fetched}");
}
