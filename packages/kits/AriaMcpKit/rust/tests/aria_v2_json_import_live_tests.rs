// codechi:test rit
//! Public selected-v2 JSON-import durability contracts.

use std::{collections::BTreeMap, fs, path::PathBuf};

use aria_mcp::estate_registry::EstateRegistry;
use serving_lib::JsonValue;

use crate::scratch;
use scratch::ScratchDir;

use crate::test_support;

use test_support::SelectedV2Session;

fn args(entries: Vec<(&str, serde_json::Value)>) -> BTreeMap<String, JsonValue> {
    entries
        .into_iter()
        .map(|(key, value)| (key.to_owned(), JsonValue::try_from(value).unwrap()))
        .collect()
}

/// Writes a JSON seed into a scratch directory of its own. The caller binds the
/// guard for the whole test, so the seed is removed whether or not the test passes.
fn temp_seed(name: &str, body: &str) -> (ScratchDir, PathBuf) {
    let scratch = ScratchDir::new(&format!("aria-v2-json-import-{name}"));
    let path = scratch.join("seed.json");
    fs::write(&path, body).expect("test seed must be writable");
    (scratch, path)
}

#[test]
fn selected_json_import_rejects_a_malformed_seed_without_any_durable_write() {
    let session = SelectedV2Session::new(EstateRegistry::new_inmemory_bare());
    let before = session
        .coord
        .lock()
        .unwrap()
        .all_drawers(&session.default.handle)
        .expect("baseline drawer read must succeed");
    let (_scratch, path) = temp_seed("invalid", "{ this is not valid JSON }");

    let result = session
        .call(
            "moot_json_import",
            &args(vec![("path", serde_json::json!(path.display().to_string()))]),
        )
        .expect("selected-v2 JSON import must render a tool envelope");

    assert_eq!(result["isError"], serde_json::json!(true), "{result:?}");
    let after = session
        .coord
        .lock()
        .unwrap()
        .all_drawers(&session.default.handle)
        .expect("post-refusal drawer read must succeed");
    assert_eq!(after.len(), before.len(), "a malformed selected-v2 import must write zero drawers");
}

#[test]
fn selected_json_import_persists_records_and_returns_the_opted_in_id_map() {
    let session = SelectedV2Session::new(EstateRegistry::new_inmemory_bare());
    let (_scratch, path) = temp_seed("durable", r#"{
        "format_version": 1,
        "name": "selected-v2-durable",
        "records": [
            {"id":"source-a","content":"selected v2 JSON durable alpha","event_time":"2026-09-09T00:00:00Z","room":"handoff/room"},
            {"id":"source-b","content":"selected v2 JSON durable beta","event_time":"2026-09-09T00:01:00Z","room":"handoff/room"}
        ]
    }"#);

    let result = session.call(
        "moot_json_import",
        &args(vec![
            ("path", serde_json::json!(path.display().to_string())),
            ("return_id_map", serde_json::json!(true)),
        ]),
    ).expect("selected-v2 JSON import must render a receipt");

    assert_eq!(result["isError"], false, "valid import must succeed: {result}");
    let data = &result["structuredContent"]["data"];
    assert_eq!(data["drawers_written"], 2, "both seed records must be imported: {result}");
    let map = data["id_map"].as_object().expect("structured id map");
    assert_eq!(map.len(), 2);
    for source_id in ["source-a", "source-b"] {
        let drawer_id = map[source_id].as_str().expect("source record maps to drawer UUID");
        uuid::Uuid::parse_str(drawer_id).expect("mapped drawer id is canonical UUID");
    }
    // content[0] receipt, content[1] the opted-in id_map block, content[2] the
    // serialized structured payload every v2 result carries.
    assert_eq!(result["content"].as_array().map(Vec::len), Some(3),
        "return_id_map:true must append an id_map block ahead of the serialized payload");

    let drawers = session.coord.lock().unwrap()
        .all_drawers(&session.default.handle).expect("durable drawer read");
    for content in ["selected v2 JSON durable alpha", "selected v2 JSON durable beta"] {
        assert!(drawers.iter().any(|drawer| drawer.content == content),
            "selected-v2 import must durably persist {content:?}");
    }
}

/// A record missing `event_time` is a decode failure of the caller's file: an
/// `invalid_argument` refusal carrying the bridge's message, which names the
/// record. Nothing is written.
#[test]
fn selected_json_import_missing_event_time_is_an_invalid_argument_refusal() {
    let session = SelectedV2Session::new(EstateRegistry::new_inmemory_bare());
    let (_scratch, path) = temp_seed("missing-event-time", r#"{
        "format_version": 1,
        "name": "missing-event-time",
        "records": [{"id":"r1","content":"no event time","room":"handoff/room"}]
    }"#);
    let result = session
        .call("moot_json_import", &args(vec![("path", serde_json::json!(path.display().to_string()))]))
        .expect("a seed decode failure is an operational refusal, not a transport fault");

    assert_eq!(result["isError"], serde_json::json!(true), "{result:?}");
    let error = &result["structuredContent"]["error"];
    assert_eq!(error["code"], "invalid_argument", "{result:?}");
    assert_eq!(error["retryable"], serde_json::json!(false), "{result:?}");
    let message = error["message"].as_str().expect("the refusal carries the bridge message");
    for fragment in ["record[0]", "\"r1\"", "event_time is missing"] {
        assert!(message.contains(fragment), "message must name the record and field; got: {message}");
    }
    let after = session.coord.lock().unwrap().all_drawers(&session.default.handle).expect("drawer read");
    assert!(after.is_empty(), "a refused import must write zero drawers");
}

/// A path that does not resolve is the availability refusal, not a decode-class
/// refusal: the no-oracle rule for paths applies.
#[test]
fn selected_json_import_nonexistent_path_stays_mobility_unavailable() {
    let session = SelectedV2Session::new(EstateRegistry::new_inmemory_bare());
    let scratch = ScratchDir::new("aria-v2-json-import-absent");
    let path = scratch.join("absent.json");
    let result = session
        .call("moot_json_import", &args(vec![("path", serde_json::json!(path.display().to_string()))]))
        .expect("an absent seed is an operational refusal, not a transport fault");
    assert_eq!(result["isError"], serde_json::json!(true), "{result:?}");
    let error = &result["structuredContent"]["error"];
    assert_eq!(error["code"], "mobility_unavailable", "{result:?}");
    assert_eq!(error["message"], "The requested data-mobility operation is unavailable in the selected estate.", "{result:?}");
}

/// A seed of 9 records into one wing, on a SQLite estate, with the
/// coordinator's wing-lexicon budget lowered to 8 by the test seam so the wing
/// is over it. The rows commit, so the call succeeds with its id map while the
/// derived-signal tail reports lexicon budgetExceeded in an incomplete
/// maintenance receipt. Wing LSA is disabled and contributes no debt. Every
/// written drawer is counted onto the encode stream.
// The catalog override has a process fallback read by every registry constructor.
#[test]
fn selected_json_import_over_budget_wing_succeeds_with_owed_signals_and_every_encode_counted() {
    // A hang guard, not a timing assertion: it only stops a child that never finishes.
    if crate::reexec::run_in_child_within(std::time::Duration::from_secs(1_800)) {
        return;
    }

    let scratch = ScratchDir::new("aria-v2-json-import-budget");
    genius_locus_kit::EstateCatalog::set_configuration_directory_override(Some(scratch.path().to_path_buf()));
    let path = scratch.join("estate.sqlite");
    let registry = EstateRegistry::new_sqlite(&path.display().to_string(), "json-import-budget-owner")
        .expect("SQLite estate opens");
    let session = SelectedV2Session::new(registry);
    session.coord.lock().unwrap().set_wing_lexicon_budget_for_tests(8);
    let count: usize = 9;
    let records: Vec<_> = (0..count).map(|i| serde_json::json!({
        "id": format!("record-{i}"), "content": format!("ledger entry term{i} filed"),
        "event_time": "2026-09-09T00:00:00Z", "wing": "archive", "room": "ledger",
    })).collect();
    let (_seed_scratch, seed) = temp_seed("budget", &serde_json::json!({
        "format_version": 1, "name": "over-budget-wing", "records": records,
    }).to_string());

    let result = session.call("moot_json_import", &args(vec![
        ("path", serde_json::json!(seed.display().to_string())),
        ("return_id_map", serde_json::json!(true)),
    ])).expect("selected-v2 JSON import must render a receipt");

    assert_eq!(result["isError"], false, "rows committed, so the import succeeds: {result}");
    let data = &result["structuredContent"]["data"];
    assert_eq!(data["drawers_written"], count);
    assert_eq!(data["enqueued_for_encode"], count, "every written drawer is owed an encode");
    assert_eq!(data["id_map"].as_object().map(|m| m.len()), Some(count));
    let maintenance = &data["maintenance"];
    assert_eq!(maintenance["completed"], false, "{maintenance}");
    assert_eq!(maintenance["touched_wing_count"], 1, "{maintenance}");
    let owed: Vec<(String, String)> = maintenance["owed_signals"].as_array().expect("owed signals").iter()
        .map(|o| (o["lane"].as_str().unwrap().to_owned(), o["reason"].as_str().unwrap().to_owned())).collect();
    assert!(owed.contains(&("lexicon".into(), "budgetExceeded".into())), "{owed:?}");
    // Wing LSA is off (WING_LSA_ENABLED): the tail never runs the lsa lane, so it owes nothing there.
    assert!(owed.iter().all(|(lane, _)| lane != "lsa"), "{owed:?}");
    assert_eq!(maintenance["owed_signal_count"], owed.len());
    assert!(maintenance.get("failure").is_none(), "the tail ran: {maintenance}");
}
