// codechi:test rit
//! Near-epoch Drawer instants through the selected memory and fact reads.

use std::collections::BTreeMap;
use std::{fs, path::Path};

use aria_mcp::{
    dispatcher::Dispatcher,
    estate_registry::{EstateOpening, EstateRegistry},
};
use serving_lib::JsonValue;

use crate::test_support::SelectedV2Session;

use super::support::{assert_conforms, iso8601_utc, released_output_schema, vector};

// ---------------------------------------------------------------------------
// Near-epoch Drawer instants through the selected surface.
//
// The contract is Tests/Conformance/aria_drawer_milliseconds.json. A Drawer's
// instants are stored in epoch milliseconds: 1970-01-01T00:00:01Z is stored as
// 1000 and 1969-12-31T23:59:59Z as -1000. A read that takes these values as
// seconds renders 1000 as 00:16:40Z and -1000 as 23:43:20Z, so these tests
// assert the rendered instant, not only the stored value.
// ---------------------------------------------------------------------------

/// The `aria_drawer_milliseconds.json` vectors, read from the shared conformance
/// directory the way `shared_vectors` (in `monitoring.rs`) reads the ARIA v2 fixture.
fn drawer_millisecond_vectors() -> serde_json::Value {
    let manifest_dir = std::env::var("CARGO_MANIFEST_DIR")
        .expect("CARGO_MANIFEST_DIR must be set during cargo test");
    let fixture_path = Path::new(&manifest_dir)
        .parent()
        .expect("rust manifest must sit beneath AriaMcpKit")
        .join("Tests/Conformance/aria_drawer_milliseconds.json");
    let raw = fs::read_to_string(&fixture_path).unwrap_or_else(|error| {
        panic!("read drawer millisecond vectors at {}: {error}", fixture_path.display())
    });
    serde_json::from_str(&raw).expect("drawer millisecond vectors must be valid JSON")
}

/// The positive and negative near-epoch entries of the contract, in fixture order.
fn near_epoch_vectors() -> Vec<serde_json::Value> {
    let fixture = drawer_millisecond_vectors();
    ["positive_near_epoch", "negative_near_epoch"]
        .into_iter()
        .map(|name| vector(&fixture, name).clone())
        .collect()
}

/// The wing the near-epoch memories are filed under, so `moot_memory_list` reads
/// exactly those rows.
const NEAR_EPOCH_WING: &str = "Near Epoch Tests";

/// A minimal selected estate: transient, with no seeded charter rows, so an
/// exact-ID read sees only what the test filed.
fn near_epoch_session() -> SelectedV2Session {
    SelectedV2Session::new(EstateRegistry::new_inmemory_with(EstateOpening::TRANSIENT))
}

/// The argument map a selected call takes, built from one JSON object.
fn selected_arguments(value: serde_json::Value) -> BTreeMap<String, JsonValue> {
    serving_lib::JsonValue::try_from(value).ok().and_then(|value| value.as_object().cloned()).expect("test arguments must decode")
}

/// Files one impatient memory at `event_time` through `moot_file_memory` and
/// returns its memory ID. Impatient filing puts the row in the lexical index
/// before a search runs.
fn file_near_epoch_memory(session: &SelectedV2Session, label: &str, event_time: &str) -> String {
    let content = format!("near epoch probe {label}");
    let result = session
        .call("moot_file_memory", &selected_arguments(serde_json::json!({
            "content": content.as_str(),
            "subject": content.as_str(),
            "location": "near-epoch-tests",
            "wing": NEAR_EPOCH_WING,
            "event_time": event_time,
            "impatient": true,
        })))
        .expect("filing must not be a transport fault");
    assert_ne!(result["isError"], serde_json::json!(true), "filing must succeed: {result}");
    result["structuredContent"]["data"]["memory_id"]
        .as_str()
        .expect("filing returns a memory_id")
        .to_owned()
}

/// The raw instants of the stored Drawer `memory_id`, as `(event_time, filed_at)`
/// in epoch milliseconds. The values come from the coordinator, so no renderer
/// sits between the store and the assertion.
fn stored_instants(session: &SelectedV2Session, memory_id: &str) -> (i64, i64) {
    let coordinator = session.coord.lock().expect("coordinator lock");
    let drawers = coordinator
        .all_drawers_bounded(&session.default.handle, None)
        .expect("drawers must read back");
    let drawer = drawers
        .iter()
        .find(|drawer| drawer.id.eq_ignore_ascii_case(memory_id))
        .unwrap_or_else(|| panic!("stored drawer {memory_id} must exist"));
    (drawer.event_time, drawer.filed_at)
}

/// The schema a client reads for the field at `pointer` in the output of `tool`,
/// taken from `tools/list` like `released_output_schema`.
fn released_field_schema(dispatcher: &Dispatcher, tool: &str, pointer: &str) -> serde_json::Value {
    released_output_schema(dispatcher, tool)
        .pointer(pointer)
        .unwrap_or_else(|| panic!("{tool} output schema lacks {pointer}"))
        .clone()
}

/// Each contract vector is filed through `moot_file_memory` with its ISO event
/// time, and the raw stored milliseconds are asserted first. The memory is then read
/// three ways: `moot_memory_get` at full depth, `moot_memory_list` on its wing and
/// `moot_memory_search` on its probe text. Each read must return exactly the filed
/// memory ID, and its event time must be the contract's rendered instant and a
/// valid RFC 3339 UTC date-time under the released schema of that field. Rendering
/// mismatches are collected, so one run reports every read that renders the wrong
/// instant.
#[test]
fn selected_memory_reads_preserve_near_epoch_milliseconds() {
    const MEMORY_ROW_EVENT_TIME: &str = "/properties/data/properties/memories/items/properties/event_time";
    const SEARCH_ROW_EVENT_TIME: &str = "/properties/data/properties/results/items/properties/event_time";

    let mut mismatches: Vec<String> = Vec::new();
    for entry in near_epoch_vectors() {
        let name = entry["name"].as_str().expect("vector name");
        let event_time = entry["event_time"].as_str().expect("vector event_time");
        let stored_millis = entry["stored_event_time_millis"].as_i64().expect("vector stored milliseconds");
        let expected = entry["expected_event_time"].as_str().expect("vector expected_event_time");

        let session = near_epoch_session();
        let memory_id = file_near_epoch_memory(&session, name, event_time);
        let (stored_event_time, _) = stored_instants(&session, &memory_id);
        assert_eq!(stored_event_time, stored_millis, "{name}: the filed instant must be stored in milliseconds");

        let get = session
            .call("moot_memory_get", &selected_arguments(serde_json::json!({
                "memory_id": memory_id.as_str(),
                "depth": "full",
            })))
            .expect("get must not be a transport fault");
        assert_ne!(get["isError"], serde_json::json!(true), "{name}: get must succeed: {get}");
        let got = &get["structuredContent"]["data"]["memories"][0];
        assert_eq!(got["memory_id"], memory_id.as_str(), "{name}: get returns the filed memory");
        assert_conforms(
            &got["event_time"],
            &released_field_schema(&session.dispatcher, "moot_memory_get", MEMORY_ROW_EVENT_TIME),
            &format!("{name}: moot_memory_get memories[0].event_time"),
        );
        if got["event_time"].as_str() != Some(expected) {
            mismatches.push(format!("{name}: moot_memory_get event_time {} != {expected}", got["event_time"]));
        }

        let listed = session
            .call("moot_memory_list", &selected_arguments(serde_json::json!({ "wing": NEAR_EPOCH_WING })))
            .expect("list must not be a transport fault");
        assert_ne!(listed["isError"], serde_json::json!(true), "{name}: list must succeed: {listed}");
        let rows = listed["structuredContent"]["data"]["memories"].as_array().expect("list returns memories");
        let listed_ids: Vec<&str> = rows.iter().filter_map(|row| row["memory_id"].as_str()).collect();
        assert_eq!(listed_ids, vec![memory_id.as_str()], "{name}: list returns exactly the filed memory: {listed}");
        let listed_row = &rows[0];
        assert_conforms(
            &listed_row["event_time"],
            &released_field_schema(&session.dispatcher, "moot_memory_list", MEMORY_ROW_EVENT_TIME),
            &format!("{name}: moot_memory_list memories[0].event_time"),
        );
        if listed_row["event_time"].as_str() != Some(expected) {
            mismatches.push(format!("{name}: moot_memory_list event_time {} != {expected}", listed_row["event_time"]));
        }

        let searched = session
            .call("moot_memory_search", &selected_arguments(serde_json::json!({
                "query": "near epoch probe",
                "limit": 10,
            })))
            .expect("search must not be a transport fault");
        assert_ne!(searched["isError"], serde_json::json!(true), "{name}: search must succeed: {searched}");
        let hits = searched["structuredContent"]["data"]["results"].as_array().expect("search returns results");
        let hit_ids: Vec<&str> = hits.iter().filter_map(|hit| hit["memory_id"].as_str()).collect();
        assert_eq!(hit_ids, vec![memory_id.as_str()], "{name}: search returns exactly the filed memory: {searched}");
        let hit = &hits[0];
        assert_conforms(
            &hit["event_time"],
            &released_field_schema(&session.dispatcher, "moot_memory_search", SEARCH_ROW_EVENT_TIME),
            &format!("{name}: moot_memory_search results[0].event_time"),
        );
        if hit["event_time"].as_str() != Some(expected) {
            mismatches.push(format!("{name}: moot_memory_search event_time {} != {expected}", hit["event_time"]));
        }
    }
    assert!(
        mismatches.is_empty(),
        "selected reads must render each filed instant exactly:\n{}",
        mismatches.join("\n")
    );
}

/// A fact anchored to a near-epoch source is hydrated from that source when
/// `moot_fact_search` reads it. Each contract vector is filed as a memory, a fact is
/// filed against that memory through `moot_file_fact`, and the search must return the
/// fact with that source ID. The source's `source_event_time` must be the contract's
/// rendered instant. Its `source_filed_at` must equal the stored filed instant of the
/// same source, so the test pins no wall-clock value. Mismatches are collected as in
/// `selected_memory_reads_preserve_near_epoch_milliseconds`.
#[test]
fn selected_anchored_fact_sources_preserve_near_epoch_milliseconds() {
    const FACT_SOURCE_EVENT_TIME: &str = "/properties/data/properties/facts/items/properties/source_event_time";
    const FACT_SOURCE_FILED_AT: &str = "/properties/data/properties/facts/items/properties/source_filed_at";

    let mut mismatches: Vec<String> = Vec::new();
    for entry in near_epoch_vectors() {
        let name = entry["name"].as_str().expect("vector name");
        let event_time = entry["event_time"].as_str().expect("vector event_time");
        let stored_millis = entry["stored_event_time_millis"].as_i64().expect("vector stored milliseconds");
        let expected = entry["expected_event_time"].as_str().expect("vector expected_event_time");

        let session = near_epoch_session();
        let source_id = file_near_epoch_memory(&session, name, event_time);
        let (stored_event_time, stored_filed_at) = stored_instants(&session, &source_id);
        assert_eq!(stored_event_time, stored_millis, "{name}: the source instant must be stored in milliseconds");

        let filed = session
            .call("moot_file_fact", &selected_arguments(serde_json::json!({
                "subject": "Lighthouse",
                "predicate": "keeps",
                "object": format!("Log Book {name}"),
                "source_memory_id": source_id.as_str(),
            })))
            .expect("file_fact must not be a transport fault");
        assert_ne!(filed["isError"], serde_json::json!(true), "{name}: file_fact must succeed: {filed}");

        let searched = session
            .call("moot_fact_search", &selected_arguments(serde_json::json!({ "query": "Lighthouse" })))
            .expect("fact_search must not be a transport fault");
        assert_ne!(searched["isError"], serde_json::json!(true), "{name}: fact_search must succeed: {searched}");
        let facts = searched["structuredContent"]["data"]["facts"].as_array().expect("fact_search returns facts");
        let fact = facts
            .iter()
            .find(|fact| fact["source_memory_id"].as_str() == Some(source_id.as_str()))
            .unwrap_or_else(|| panic!("{name}: fact_search must return the fact anchored to {source_id}: {searched}"));

        assert_conforms(
            &fact["source_event_time"],
            &released_field_schema(&session.dispatcher, "moot_fact_search", FACT_SOURCE_EVENT_TIME),
            &format!("{name}: moot_fact_search facts[0].source_event_time"),
        );
        if fact["source_event_time"].as_str() != Some(expected) {
            mismatches.push(format!("{name}: moot_fact_search source_event_time {} != {expected}", fact["source_event_time"]));
        }

        let filed_at = iso8601_utc(stored_filed_at);
        assert_conforms(
            &fact["source_filed_at"],
            &released_field_schema(&session.dispatcher, "moot_fact_search", FACT_SOURCE_FILED_AT),
            &format!("{name}: moot_fact_search facts[0].source_filed_at"),
        );
        if fact["source_filed_at"].as_str() != Some(filed_at.as_str()) {
            mismatches.push(format!(
                "{name}: moot_fact_search source_filed_at {} != stored source filed_at {filed_at}",
                fact["source_filed_at"]
            ));
        }
    }
    assert!(
        mismatches.is_empty(),
        "anchored fact sources must render each source instant exactly:\n{}",
        mismatches.join("\n")
    );
}
