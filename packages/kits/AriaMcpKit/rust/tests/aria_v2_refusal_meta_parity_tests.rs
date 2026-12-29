// codechi:test rit
//! Selected tools/call refusal contract; decoder errors remain separately tested.
use crate::test_support;
use aria_mcp::{estate_posture::EstatePosture, estate_registry::EstateRegistry};
use serving_lib::JsonValue;
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};
use test_support::SelectedV2Session;

const LABELS: &[&str] = &[
    "precise malformed common start date", "composed malformed common start date",
    "moment malformed common start date", "composed gathered unit missing span score",
    "empty scoped cue", "composed time window missing end date", "unknown recall filter",
    "unknown temporal selector", "topic routed missing room", "lexicon expanded missing wing",
    "unknown compression", "unknown preservation", "compression work limit", "foreign recall estate",
    "unknown precise composition", "unknown shaped preset", "frozen refusal of a mutating tool",
    "memory_list_foreign_estate", "hunt_contradictions_foreign_estate",
    "propose_contradictions_foreign_estate",
    "read operation: unknown memory on moot_memory_get",
    "write operation: unknown memory on correct_exportability",
    "argument refused after decode: malformed event-window bound",
    "foreign estate moot_lens_keystones",
    "foreign estate moot_lens_constellation",
    "foreign estate moot_lens_free_association",
    "foreign estate moot_lens_bias",
    "foreign estate moot_lens_cohesion",
    "foreign estate moot_lens_contradiction",
    "foreign estate moot_lens_theme_weather",
    "foreign estate moot_lens_latent_themes",
    "foreign estate moot_lens_drift",
    "foreign estate moot_lens_trust_synthesis",
    "foreign estate moot_lens_partial_cue",
    "foreign estate moot_lens_anticipate",
    "foreign estate moot_lens_node_motion",
    "foreign estate moot_lens_successors",
    "foreign estate moot_lens_overlap",
    "foreign estate moot_lens_divergence",
    "foreign estate moot_lens_associations",
    "foreign estate moot_lens_concepts",
    "foreign estate moot_lens_apriori",
    "foreign estate moot_lens_moment",
    "foreign estate moot_lens_rhythm",
    "foreign estate moot_lens_precedence",
    "foreign estate moot_lens_complexity",
    "foreign estate moot_file_memory",
    "foreign estate moot_memory_get",
    "foreign estate moot_memory_search",
    "foreign estate moot_update_memory",
    "foreign estate moot_withdraw_memory",
    "foreign estate moot_erase_memory",
    "foreign estate moot_confirm_memory",
    "foreign estate moot_move_memory",
    "foreign estate moot_link_memories",
    "foreign estate moot_review_tunnel",
    "foreign estate precedes user-only accept on moot_update_memory",
    "foreign estate moot_recall_temporal",
    "foreign estate moot_recall_connected",
    "foreign estate moot_recall_shaped",
    "foreign estate moot_recall_scoped",
    "foreign estate moot_recall_composed",
    "foreign estate moot_recall_distilled",
    "foreign estate moot_recall_vague",
    "foreign estate moot_recall_walk",
    "foreign estate moot_recall_shaped explicit signal",
];

#[test]
fn malformed_temporal_bounds_precede_foreign_estate_admission() {
    let session = SelectedV2Session::new(EstateRegistry::new_inmemory());
    let mut failures = Vec::new();
    for key in ["from", "to"] {
        let arguments = serving_lib::JsonValue::try_from(json!({
            "query": "window probe",
            "estate_id": "abcdefab-cdef-abcd-efab-cdefabcdefab",
            key: "June 2024",
        })).expect("temporal arguments").as_object().expect("temporal arguments").clone();
        let message = format!("Argument '{key}' must be an ISO-8601 date (YYYY-MM-DD) or instant (YYYY-MM-DDTHH:MM:SSZ).");
        match session.call("moot_recall_temporal", &arguments) {
            Ok(result) => failures.push(format!("Malformed {key} must throw before foreign-estate runner admission; actual {result}")),
            Err(error) => {
                assert_eq!(error.code, -32602);
                assert_eq!(error.message, message);
                let expected = json!({
                    "code": "invalid_argument", "message": message, "path": format!("$.{key}"),
                });
                assert_eq!(error.data, Some(expected));
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

// All 66 fixture refusals must traverse the live/frozen dispatchers and match full error/meta envelopes.
#[test]
fn every_fixture_refusal_carries_the_fixture_error_and_the_four_member_meta() {
    let fixture: Value = serde_json::from_str(include_str!("../../Tests/Conformance/aria_v2_refusal_meta_parity.json")).unwrap();
    let cases = fixture["cases"].as_array().expect("cases array");
    let labels: BTreeSet<_> = cases.iter().map(|c| c["label"].as_str().expect("label")).collect();
    assert_eq!(cases.len(), LABELS.len(), "duplicate or missing refusal case");
    assert_eq!(labels, LABELS.iter().copied().collect(), "unknown or missing refusal case");
    let live = SelectedV2Session::new(EstateRegistry::new_inmemory());
    let mut frozen = SelectedV2Session::new(EstateRegistry::new_inmemory());
    frozen.dispatcher = frozen.dispatcher.with_posture(EstatePosture::Frozen);
    // The catalogs are immutable for these sessions; one help oracle per posture
    // supplies the same build/digest members to every fixture comparison.
    let live_help = live.call("moot_help", &BTreeMap::new()).expect("help");
    let frozen_help = frozen.call("moot_help", &BTreeMap::new()).expect("help");
    let mut failures = Vec::new();
    for case in cases {
        let label = case["label"].as_str().unwrap();
        let session = if case["frozen"] == true { &frozen } else { &live };
        if let Some(setup) = case.get("setup") {
            let fields = setup.as_object().expect("setup object");
            assert_eq!(fields.keys().map(String::as_str).collect::<BTreeSet<_>>(), BTreeSet::from(["memories"]));
            let memories = fields["memories"].as_array().expect("memories array");
            assert!(!memories.is_empty(), "{label}: nonempty setup memories");
            for memory in memories {
                let record = memory.as_object().expect("memory object");
                assert_eq!(record.keys().map(String::as_str).collect::<BTreeSet<_>>(), BTreeSet::from(["content", "subject", "location"]));
                for key in ["content", "subject", "location"] {
                    assert!(record[key].as_str().is_some_and(|value| !value.is_empty()), "{label}: nonempty setup {key}");
                }
                let arguments: BTreeMap<String, JsonValue> = JsonValue::try_from(memory.clone()).unwrap().as_object().expect("setup arguments").clone();
                let filed = session.call("moot_file_memory", &arguments).expect("setup selected filing must dispatch");
                assert_ne!(filed["isError"], true, "{label}: setup must file a real memory: {filed}");
            }
        }
        let help = if case["frozen"] == true { &frozen_help } else { &live_help };
        let help_meta = &help["structuredContent"]["meta"];
        assert!(help_meta["build_id"].is_string() && help_meta["capability_digest"].is_string());
        let arguments: BTreeMap<String, JsonValue> = JsonValue::try_from(case["arguments"].clone()).unwrap().as_object().expect("arguments").clone();
        let failures_before = failures.len();
        match session.call(case["tool"].as_str().unwrap(), &arguments) {
            Err(error) => failures.push(format!("{label}: expected runner refusal, got JSON-RPC {error:?}")),
            Ok(result) => {
                let expected_meta = json!({"build_id":help_meta["build_id"], "capability_digest":help_meta["capability_digest"], "effect":case["effect"], "completeness":"incomplete"});
                if result["isError"] != true || result["structuredContent"]["error"] != case["error"] || result["structuredContent"]["meta"] != expected_meta {
                    failures.push(format!("{label}: expected error {} and meta {expected_meta}; actual {result}", case["error"]));
                }
            }
        }
        eprintln!("fixture label {}: {label}", if failures.len() == failures_before { "PASS" } else { "FAIL" });
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
