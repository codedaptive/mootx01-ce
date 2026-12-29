// codechi:test rit
//! `moot_recall_composed` on the selected v2 dispatcher: the argument grammar
//! over the shared vectors (`Tests/Conformance/aria_v2_composed_recall_arguments.json`,
//! every decode and every refusal path both ports read), and one
//! estate driven end to end: a profile memory with three sessions a month
//! apart answering it (`responds_to`), walked from the profile, split by time
//! gap, picked `trace` and `latest`, bounded by `end_date`. The recipe's
//! operator behaviour is gated in CognitionKit (`tests/composed_recall.rs`).

use std::collections::BTreeMap;

use aria_mcp::estate_registry::EstateRegistry;
use serving_lib::JsonValue;
use aria_mcp::v2::recall_lens::{V2RecallLensOperation, V2RecallLensRequest, V2RecallLensValue};
use cognition_kit::composed_recall::ComposedRecallConfig;

use crate::test_support;
use test_support::SelectedV2Session;

fn vectors() -> serde_json::Value {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("crate parent")
        .join("Tests/Conformance/aria_v2_composed_recall_arguments.json");
    serde_json::from_str(&std::fs::read_to_string(path).expect("vectors readable")).expect("vectors parse")
}

fn decode(arguments: &serde_json::Value) -> Result<V2RecallLensRequest, aria_mcp::v2::codec::V2InvalidArgument> {
    V2RecallLensRequest::decode(V2RecallLensOperation::RecallComposed, &JsonValue::try_from(arguments.clone()).unwrap())
}

#[test]
fn every_shared_decode_case_reaches_the_configuration_the_recipe_reads() {
    let vectors = vectors();
    let cases = vectors["decodes"].as_array().expect("decodes");
    assert_eq!(cases.len(), 4);
    for case in cases {
        let name = case["name"].as_str().unwrap_or("?");
        let request = decode(&case["arguments"]).unwrap_or_else(|e| panic!("{name}: {e:?}"));
        let decoded = match request.values.get("composed") {
            Some(V2RecallLensValue::Composed(config)) => (**config).clone(),
            other => panic!("{name}: no composed configuration: {other:?}"),
        };
        let expected: ComposedRecallConfig = serde_json::from_value(case["config"].clone()).expect(name);
        assert_eq!(decoded, expected, "{name}");
    }
}

#[test]
fn every_shared_refusal_is_an_invalid_argument_naming_its_path() {
    let vectors = vectors();
    let cases = vectors["refusals"].as_array().expect("refusals");
    assert_eq!(cases.len(), 37);
    for case in cases {
        let name = case["name"].as_str().unwrap_or("?");
        let path = format!("$.{}", case["path"].as_str().expect("path"));
        match decode(&case["arguments"]) {
            Ok(_) => panic!("{name}: admitted, expected a refusal at {path}"),
            Err(error) => assert_eq!(error.path, path, "{name}: {}", error.message),
        }
    }
}

macro_rules! args {
    ( $( $k:expr => $v:expr ),+ $(,)? ) => {{
        let mut m = BTreeMap::new();
        $( m.insert($k.to_string(), JsonValue::try_from(serde_json::json!($v)).unwrap()); )+
        m
    }};
}

fn session() -> SelectedV2Session {
    SelectedV2Session::new(EstateRegistry::new_inmemory_with(
        aria_mcp::estate_registry::EstateOpening::TRANSIENT,
    ))
}

/// Files one memory in the test wing at `event_time` and returns its id.
fn file(session: &SelectedV2Session, content: &str, event_time: &str) -> String {
    let subject: String = content.chars().take(40).collect();
    let result = session
        .call("moot_file_memory", &args![
            "content" => content, "subject" => subject, "location" => "composed",
            "wing" => "Composed Recall Tests", "event_time" => event_time, "impatient" => true
        ])
        .expect("filing must not be a transport fault");
    assert_ne!(result["isError"], serde_json::json!(true), "filing must succeed: {result}");
    result["structuredContent"]["data"]["memory_id"].as_str().expect("memory_id").to_owned()
}

/// The profile and its three sessions, each session `responds_to` the
/// profile. Returns the profile id and the session bodies oldest first.
fn seed(session: &SelectedV2Session) -> (String, Vec<&'static str>) {
    let profile = file(session, "Profile of Dana. Dana runs most mornings.", "2024-01-01T09:00:00Z");
    let sessions = [
        ("Dana prefers road shoes for running. She buys them in pairs.", "2024-02-01T10:00:00Z"),
        ("Dana switched to trail shoes for running. The road pair is retired.", "2024-03-01T10:00:00Z"),
        ("Dana now runs barefoot on grass. No shoes at all this spring.", "2024-04-01T10:00:00Z"),
    ];
    for (body, time) in sessions {
        let id = file(session, body, time);
        let link = session
            .call("moot_link_memories", &args!["from_id" => id, "to_id" => profile.clone(), "relationship" => "responds_to"])
            .expect("link must not be a transport fault");
        assert_ne!(link["isError"], serde_json::json!(true), "link must succeed: {link}");
    }
    (profile, sessions.iter().map(|(body, _)| *body).collect())
}

fn composed(
    session: &SelectedV2Session,
    anchor: &str,
    pick: &str,
    limit: i64,
    extra: BTreeMap<String, JsonValue>,
) -> Result<serde_json::Value, serving_lib::JSONRPCError> {
    let mut arguments = args![
        "query" => "what shoes does Dana run in",
        "gather" => serde_json::json!([{"chain": {"anchor_memory_id": anchor, "kinds": ["responds_to"], "direction": "incoming", "depth": 1}}]),
        "sequence" => serde_json::json!({"key": "event_time", "split": {"time_gap": 43200}}),
        "select" => serde_json::json!({"pick": pick}),
        "limit" => limit
    ];
    arguments.extend(extra);
    session.call("moot_recall_composed", &arguments)
}

fn rows(result: &serde_json::Value) -> Vec<serde_json::Value> {
    result["structuredContent"]["data"]["results"].as_array().cloned().unwrap_or_default()
}

fn bodies(result: &serde_json::Value) -> Vec<String> {
    rows(result).iter().map(|row| row["bestSpan"].as_str().unwrap_or("").to_owned()).collect()
}

fn stages(result: &serde_json::Value) -> serde_json::Value {
    result["structuredContent"]["meta"]["composed"].clone()
}

#[test]
fn trace_walks_the_profiles_sessions_and_returns_every_unit_oldest_first_bodies_whole() {
    let session = session();
    let (profile, sessions) = seed(&session);
    let result = composed(&session, &profile.to_uppercase(), "trace", 5, BTreeMap::new()).expect("trace");
    assert_eq!(result["isError"], false, "{result}");
    assert_eq!(result["structuredContent"]["tool"], "moot_recall_composed");
    assert_eq!(bodies(&result), sessions);
    let returned = rows(&result);
    assert_eq!(returned.iter().map(|row| row["unit"].clone()).collect::<Vec<_>>(), vec![
        serde_json::json!(0), serde_json::json!(1), serde_json::json!(2)
    ]);
    for row in &returned {
        assert_eq!(row["retrievalSource"], "composed");
        assert_eq!(row["scores"], serde_json::json!({}), "no signal requested, no column");
        assert!(row.get("replacedBy").is_none());
    }
    assert_eq!(stages(&result), serde_json::json!({
        "gathered": 3, "bounded": 3, "units": 3, "afterThreshold": 3, "picked": 3,
        "absentSignals": [], "cut": []
    }));
    let text = result["content"][0]["text"].as_str().unwrap_or("");
    assert!(text.contains("Returned 3 composed recall result(s)."), "{text}");
}

#[test]
fn latest_returns_the_newest_session_and_end_date_is_the_as_of_bound() {
    let session = session();
    let (profile, sessions) = seed(&session);
    let latest = composed(&session, &profile, "latest", 1, BTreeMap::new()).expect("latest");
    assert_eq!(bodies(&latest), vec![sessions[2]]);
    let as_of = composed(&session, &profile, "latest", 1, args!["end_date" => "2024-03-15"]).expect("as of");
    assert_eq!(bodies(&as_of), vec![sessions[1]]);
    assert_eq!(stages(&as_of)["bounded"], 2, "the later session is outside the bound");
    let budgeted = composed(&session, &profile, "latest", 1, args!["unit_budget_chars" => 10]).expect("budgeted");
    assert!(rows(&budgeted).is_empty(), "the only member does not fit the budget");
    let cut = stages(&budgeted)["cut"].as_array().cloned().unwrap_or_default();
    assert!(cut.len() == 1 && cut[0]["unit"] == 0, "{cut:?}");
}

#[test]
fn a_time_window_threshold_without_end_date_is_refused_naming_select_thresholds() {
    let session = session();
    let (profile, _) = seed(&session);
    let outcome = composed(&session, &profile, "latest", 1, args![
        "select" => serde_json::json!({"thresholds": [{"time_window": 86400}], "pick": "latest"})
    ]);
    match outcome {
        Err(error) => {
            assert_eq!(error.code, -32602);
            assert_eq!(error.data.as_ref().and_then(|d| d["path"].as_str()), Some("$.select.thresholds"));
        }
        Ok(result) => {
            // A refusal raised by the run reaches the caller as an
            // invalid_argument envelope whose message names the argument.
            assert_eq!(result["isError"], true, "{result}");
            assert_eq!(result["structuredContent"]["error"]["code"], "invalid_argument", "{result}");
            let message = result["structuredContent"]["error"]["message"].as_str().unwrap_or("");
            assert!(message.contains("'select.thresholds'"), "{result}");
        }
    }
}
