// codechi:test rit
//! The four recall setting tools through the live v2 dispatcher. A status
//! tool (`moot_recall_effort_status`, `moot_recall_candidate_pick_status`)
//! takes no argument and shows the value in force and its origin, and a frozen
//! serve answers it; a set tool (`moot_recall_effort_set`,
//! `moot_recall_candidate_pick_set`) writes the estate's preferences row and
//! the running coordinator and reports the value read back, a status then shows
//! it, a restarted coordinator installs it, and a frozen serve refuses it. A
//! value outside the set, a missing value, or any status argument is an invalid
//! argument; a server with no installed estate refuses a set; the combined tool
//! names are not in the catalog or the dispatcher.

use aria_mcp::{
    dispatcher::Dispatcher,
    estate_posture::EstatePosture,
    estate_registry::EstateRegistry,
};
use serving_lib::JSONRPCRequest;
use corpus_kit::encoder::CrossEncoderEffort;
use genius_locus_kit::estate_preference_table::{EstatePreferenceRow, EstatePreferenceTable};
use genius_locus_kit::recall_settings::{CandidatePick, RecallSettings};

const NOW: i64 = 1_790_000_000_000;

fn call(dispatcher: &Dispatcher, name: &str, arguments: serde_json::Value) -> serde_json::Value {
    let request = JSONRPCRequest::decode(&serving_lib::JsonValue::try_from(serde_json::json!({
        "jsonrpc": "2.0", "id": 1, "method": "tools/call",
        "params": { "name": name, "arguments": arguments }
    })).unwrap())
    .expect("test request must decode");
    serde_json::from_slice::<serde_json::Value>(&dispatcher.handle(&request).encoded()).expect("response must serialize")
}

fn dispatcher(registry: EstateRegistry) -> Dispatcher {
    Dispatcher::new(registry, "ARIA_MCP_Rust", "test", "test-serial", None)
}

fn table(registry: &EstateRegistry) -> EstatePreferenceTable {
    registry.coord.lock().unwrap().preference_table(&registry.default.handle).unwrap()
}

fn data(response: &serde_json::Value) -> &serde_json::Value {
    &response["result"]["structuredContent"]["data"]
}

#[test]
fn status_shows_the_default_and_a_set_persists_reads_back_and_status_then_shows_it() {
    let registry = EstateRegistry::new_inmemory();
    aria_mcp::runtime::install_recall_settings(&registry);
    let live = dispatcher(registry.clone());

    let shown = call(&live, "moot_recall_effort_status", serde_json::json!({}));
    assert_eq!(*data(&shown), serde_json::json!({"effort": "low", "origin": "default"}));
    assert_eq!(shown["result"]["structuredContent"]["meta"]["effect"], "read");
    let pick = call(&live, "moot_recall_candidate_pick_status", serde_json::json!({}));
    assert_eq!(*data(&pick), serde_json::json!({"candidate_pick": "score", "origin": "default"}));

    let set = call(&live, "moot_recall_effort_set", serde_json::json!({"effort": "high"}));
    assert_eq!(*data(&set), serde_json::json!({"origin": "setting"}));
    assert_eq!(set["result"]["structuredContent"]["meta"]["effect"], "write");
    assert_eq!(set["result"]["content"][0]["text"], "Recall effort saved (setting).");
    let set = call(&live, "moot_recall_candidate_pick_set", serde_json::json!({"candidate_pick": "legacy"}));
    assert_eq!(*data(&set), serde_json::json!({"origin": "setting"}));
    assert_eq!(set["result"]["content"][0]["text"], "Candidate pick saved (setting).");

    let effort_now = call(&live, "moot_recall_effort_status", serde_json::json!({}));
    assert_eq!(*data(&effort_now), serde_json::json!({"effort": "high", "origin": "setting"}));
    let pick_now = call(&live, "moot_recall_candidate_pick_status", serde_json::json!({}));
    assert_eq!(*data(&pick_now), serde_json::json!({"candidate_pick": "legacy", "origin": "setting"}));

    let expected = RecallSettings { effort: Some(CrossEncoderEffort::High), candidate_pick: Some(CandidatePick::Legacy) };
    assert_eq!(registry.coord.lock().unwrap().recall_settings(), expected);
    assert_eq!(RecallSettings::read(&table(&registry)), Ok(expected));

    // A restart: the coordinator forgets its settings and installs the rows again.
    registry.coord.lock().unwrap().set_recall_settings(RecallSettings::UNSET);
    aria_mcp::runtime::install_recall_settings(&registry);
    let shown = call(&dispatcher(registry.clone()), "moot_recall_effort_status", serde_json::json!({}));
    assert_eq!(*data(&shown), serde_json::json!({"effort": "high", "origin": "setting"}));
}

#[test]
fn status_reports_what_the_table_holds_when_it_differs_and_a_refused_row_blocks_the_other_rows_set() {
    let registry = EstateRegistry::new_inmemory();
    aria_mcp::runtime::install_recall_settings(&registry);
    let live = dispatcher(registry.clone());
    // A command writes the row while the server runs.
    table(&registry).set(EstatePreferenceRow::RecallEffort, "ultra", NOW).unwrap();
    let shown = call(&live, "moot_recall_effort_status", serde_json::json!({}));
    assert_eq!(*data(&shown), serde_json::json!({"effort": "low", "origin": "default", "persisted": "ultra"}));
    assert_eq!(shown["result"]["content"][0]["text"],
        "Recall effort is low (default). The estate preferences hold ultra, which this server takes at its next start.");
    // A row the reader refuses: the other row's set is refused, its recovery
    // names the status tool, and nothing is written.
    table(&registry).set(EstatePreferenceRow::RecallEffort, "extreme", NOW).unwrap();
    let refused = call(&live, "moot_recall_candidate_pick_set", serde_json::json!({"candidate_pick": "legacy"}));
    let error = &refused["result"]["structuredContent"]["error"];
    assert_eq!(error["code"], "recall_settings_unwritten");
    assert_eq!(error["recovery"], serde_json::json!({"tool": "moot_recall_candidate_pick_status", "arguments": {}}));
    assert_eq!(table(&registry).values().unwrap().len(), 1);
    assert_eq!(registry.coord.lock().unwrap().recall_settings(), RecallSettings::UNSET);
    let again = call(&live, "moot_recall_candidate_pick_status", serde_json::json!({}));
    assert_eq!(data(&again)["persisted"], "refused");
    // Setting the refused row itself replaces it.
    let fixed = call(&live, "moot_recall_effort_set", serde_json::json!({"effort": "medium"}));
    assert_eq!(*data(&fixed), serde_json::json!({"origin": "setting"}));
}

#[test]
fn a_value_outside_the_set_a_missing_value_or_a_status_argument_is_an_invalid_argument() {
    let live = dispatcher(EstateRegistry::new_inmemory());
    let refused = call(&live, "moot_recall_effort_set", serde_json::json!({"effort": "extreme"}));
    assert_eq!(refused["error"]["code"], -32602);
    assert_eq!(refused["error"]["data"]["path"], "$.effort");
    assert_eq!(refused["error"]["data"]["allowed"], serde_json::json!(["high", "low", "medium", "ultra"]));
    let refused = call(&live, "moot_recall_candidate_pick_set", serde_json::json!({"candidate_pick": "hit_rate"}));
    assert_eq!(refused["error"]["data"]["allowed"], serde_json::json!(["legacy", "score"]));
    let refused = call(&live, "moot_recall_effort_set", serde_json::json!({"candidate_pick": "score"}));
    assert_eq!(refused["error"]["code"], -32602);
    let refused = call(&live, "moot_recall_effort_set", serde_json::json!({}));
    assert_eq!(refused["error"]["code"], -32602);
    assert_eq!(refused["error"]["data"]["path"], "$.effort");
    let refused = call(&live, "moot_recall_candidate_pick_status", serde_json::json!({"candidate_pick": "score"}));
    assert_eq!(refused["error"]["code"], -32602);
    assert_eq!(refused["error"]["data"]["path"], "$.candidate_pick");
    assert_eq!(refused["error"]["message"],
        "moot_recall_candidate_pick_status is inspection-only in ARIA v2 and accepts no arguments");
    assert_eq!(refused["error"]["data"]["correction"],
        "Call moot_recall_candidate_pick_status with an empty arguments object.");
}

#[test]
fn a_server_with_no_installed_estate_refuses_a_set_and_still_answers_a_status() {
    let unpersisted = dispatcher(EstateRegistry::new_inmemory());
    let refused = call(&unpersisted, "moot_recall_effort_set", serde_json::json!({"effort": "ultra"}));
    assert_eq!(refused["result"]["structuredContent"]["error"]["code"], "recall_settings_unavailable");
    let shown = call(&unpersisted, "moot_recall_effort_status", serde_json::json!({}));
    assert_eq!(data(&shown)["effort"], "low");
}

#[test]
fn a_frozen_serve_answers_both_status_tools_and_refuses_both_set_tools() {
    let registry = EstateRegistry::new_inmemory();
    RecallSettings::write_effort(CrossEncoderEffort::Medium, &table(&registry), NOW).unwrap();
    RecallSettings::write_candidate_pick(CandidatePick::Legacy, &table(&registry), NOW).unwrap();
    aria_mcp::runtime::install_recall_settings(&registry);
    let frozen = dispatcher(registry.clone()).with_posture(EstatePosture::Frozen);

    let effort = call(&frozen, "moot_recall_effort_status", serde_json::json!({}));
    assert_eq!(*data(&effort), serde_json::json!({"effort": "medium", "origin": "setting"}));
    let pick = call(&frozen, "moot_recall_candidate_pick_status", serde_json::json!({}));
    assert_eq!(*data(&pick), serde_json::json!({"candidate_pick": "legacy", "origin": "setting"}));

    for (tool, arguments) in [("moot_recall_effort_set", serde_json::json!({"effort": "ultra"})),
                              ("moot_recall_candidate_pick_set", serde_json::json!({"candidate_pick": "score"}))] {
        let refused = call(&frozen, tool, arguments);
        assert_eq!(refused["result"]["structuredContent"]["error"]["code"], "estate_frozen", "{tool}");
    }
    assert_eq!(table(&registry).values().unwrap().len(), 2);
    assert_eq!(table(&registry).value(EstatePreferenceRow::RecallEffort).unwrap().as_deref(), Some("medium"));
    assert_eq!(registry.coord.lock().unwrap().recall_settings(),
        RecallSettings { effort: Some(CrossEncoderEffort::Medium), candidate_pick: Some(CandidatePick::Legacy) });
}

#[test]
fn the_combined_tool_names_are_gone_from_the_catalog_and_the_dispatcher() {
    let tools = aria_mcp::tool_list::build_tool_list();
    let names: std::collections::HashSet<&str> =
        tools.as_array().unwrap().iter().filter_map(|tool| tool["name"].as_str()).collect();
    for tool in ["moot_recall_effort_status", "moot_recall_effort_set",
                 "moot_recall_candidate_pick_status", "moot_recall_candidate_pick_set"] {
        assert!(names.contains(tool), "{tool}");
    }
    let live = dispatcher(EstateRegistry::new_inmemory());
    for tool in ["moot_recall_effort", "moot_recall_candidate_pick"] {
        assert!(!names.contains(tool), "{tool}");
        let refused = call(&live, tool, serde_json::json!({}));
        assert_eq!(refused["error"]["code"], -32601, "{tool}");
    }
}
