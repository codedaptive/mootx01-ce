// codechi:test rit
// event_window_tests.rs
//
// `start_date` / `end_date` are universal front-door
// arguments. The door strips them before any operation decodes, the
// row-returning operations AND them into their frame as an event-time
// window before the fetch, and a malformed or inverted bound is an
// invalid_argument error on those operations.

use std::collections::BTreeMap;

use aria_mcp::estate_registry::EstateRegistry;
use serving_lib::JsonValue;

use crate::test_support;
use test_support::SelectedV2Session;

macro_rules! args {
    () => { BTreeMap::new() };
    ( $( $k:expr => $v:expr ),+ $(,)? ) => {{
        let mut m = BTreeMap::new();
        $( m.insert($k.to_string(), JsonValue::try_from(serde_json::json!($v)).unwrap()); )+
        m
    }};
}

const WING: &str = "Event Window Tests";

/// No charter rows: the probe searches compare exact id sets, and the seven
/// seeded charter hints would otherwise ride along as low-score candidates.
fn session() -> SelectedV2Session {
    SelectedV2Session::new(EstateRegistry::new_inmemory_with(
        aria_mcp::estate_registry::EstateOpening::TRANSIENT,
    ))
}

fn data(result: &serde_json::Value) -> &serde_json::Value {
    &result["structuredContent"]["data"]
}

fn file(session: &SelectedV2Session, content: &str, event_time: &str) -> String {
    let result = session
        .call("moot_file_memory", &args![
            "content" => content, "subject" => content, "location" => "window-tests",
            "wing" => WING, "event_time" => event_time, "impatient" => true
        ])
        .expect("filing must not be a transport fault");
    assert_ne!(result["isError"], serde_json::json!(true), "filing must succeed: {result}");
    data(&result)["memory_id"].as_str().expect("memory_id").to_owned()
}

fn search_ids(session: &SelectedV2Session, extra: BTreeMap<String, JsonValue>) -> (Vec<String>, serde_json::Value) {
    let mut arguments = args!["query" => "window probe", "limit" => 10];
    arguments.extend(extra);
    let result = session.call("moot_memory_search", &arguments).expect("search must not be a transport fault");
    let mut ids: Vec<String> = data(&result)["results"].as_array().unwrap_or(&vec![])
        .iter().filter_map(|r| r["memory_id"].as_str().map(str::to_owned)).collect();
    ids.sort();
    (ids, result)
}

fn sorted(mut ids: Vec<String>) -> Vec<String> { ids.sort(); ids }

/// Both keys are stripped at the door on every operation: none answers
/// with an unknown-argument decode error.
#[test]
fn both_keys_are_stripped_before_decode_on_every_operation() {
    let session = session();
    for (name, mut arguments) in [
        ("moot_memory_search", args!["query" => "anything at all"]),
        ("moot_recall_precise", args!["query" => "anything at all"]),
        ("moot_memory_list", args!["wing" => WING]),
        ("moot_fact_search", args!["query" => "anything"]),
        ("moot_estate_status", args![]),
    ] {
        arguments.insert("start_date".to_owned(), JsonValue::try_from(serde_json::json!("2024-01-01")).unwrap());
        arguments.insert("end_date".to_owned(), JsonValue::try_from(serde_json::json!("2024-12-31")).unwrap());
        let outcome = session.call(name, &arguments);
        let text = format!("{outcome:?}");
        assert!(!(text.contains("start_date") && text.to_lowercase().contains("unknown")),
            "{name}: the keys must not reach the decoder: {text}");
    }
}

/// Search, list and fact search keep only rows whose event time is inside
/// the window; a date-only bound covers its whole UTC day.
#[test]
fn window_filters_search_list_and_fact_rows() {
    let session = session();
    let older = file(&session, "window probe older", "2020-01-15T10:00:00Z");
    let newer = file(&session, "window probe newer", "2024-06-01T10:00:00Z");
    let both = sorted(vec![older.clone(), newer.clone()]);

    let (all, result) = search_ids(&session, args![]);
    assert_eq!(all, both, "{result}");
    let (since, result) = search_ids(&session, args!["start_date" => "2022-01-01"]);
    assert_eq!(since, vec![newer.clone()], "{result}");
    let (until, result) = search_ids(&session, args!["end_date" => "2021-01-01"]);
    assert_eq!(until, vec![older.clone()], "{result}");
    let (day, result) = search_ids(&session, args!["start_date" => "2024-06-01", "end_date" => "2024-06-01"]);
    assert_eq!(day, vec![newer.clone()], "{result}");

    let list_ids = |extra: BTreeMap<String, JsonValue>| {
        let mut arguments = args!["wing" => WING];
        arguments.extend(extra);
        let result = session.call("moot_memory_list", &arguments).expect("list");
        let ids: Vec<String> = data(&result)["memories"].as_array().unwrap_or(&vec![])
            .iter().filter_map(|r| r["memory_id"].as_str().map(str::to_owned)).collect();
        (sorted(ids), result)
    };
    let (unwindowed, result) = list_ids(args![]);
    assert_eq!(unwindowed, both, "{result}");
    let (listed, result) = list_ids(args!["start_date" => "2022-01-01"]);
    assert_eq!(listed, vec![newer.clone()], "{result}");

    for (time, object) in [("2020-01-15T10:00:00Z", "older"), ("2024-06-01T10:00:00Z", "newer")] {
        let filed = session.call("moot_file_fact", &args![
            "subject" => "window probe", "predicate" => "is", "object" => object, "event_time" => time
        ]).expect("file fact");
        assert_ne!(filed["isError"], serde_json::json!(true), "{filed}");
    }
    let facts = session.call("moot_fact_search", &args!["subject" => "window probe", "start_date" => "2022-01-01"]).expect("fact search");
    let objects: Vec<String> = data(&facts)["facts"].as_array().map(|rows| rows
        .iter().filter_map(|f| f["object"].as_str().map(str::to_owned)).collect()).unwrap_or_default();
    assert_eq!(objects, vec!["newer".to_owned()], "{facts}");
}

/// A malformed or inverted bound is an invalid_argument error on a
/// row-returning operation and ignored by a write.
#[test]
fn malformed_bounds_are_invalid_on_reads_and_ignored_by_writes() {
    let session = session();
    let malformed = session.call("moot_memory_search", &args!["query" => "window probe", "start_date" => "June 2024"]);
    let text = format!("{malformed:?}");
    assert!(text.contains("invalid_argument") || text.contains("start_date"), "{text}");
    assert!(malformed.as_ref().map_or(true, |r| data(r)["results"].is_null()), "{text}");

    let inverted = session.call("moot_memory_search", &args![
        "query" => "window probe", "start_date" => "2024-06-02", "end_date" => "2024-06-01"
    ]);
    assert!(inverted.as_ref().map_or(true, |r| data(r)["results"].is_null()), "{inverted:?}");

    // Fact search answers a malformed bound with the invalid_argument refusal
    // pinned by the shared fixture aria_v2_argument_error_parity.json.
    let facts = session.call("moot_fact_search", &args!["query" => "window probe", "start_date" => "June 2024"])
        .expect("a malformed bound is a refusal, not a transport fault");
    assert_eq!(facts["isError"], serde_json::json!(true), "{facts}");
    assert_eq!(facts["structuredContent"]["error"]["code"], "invalid_argument", "{facts}");

    let filed = session.call("moot_file_memory", &args![
        "content" => "window probe write", "subject" => "window probe write",
        "location" => "window-tests", "start_date" => "June 2024"
    ]).expect("a write is not a transport fault");
    assert_ne!(filed["isError"], serde_json::json!(true), "a write ignores the window: {filed}");
}

/// A canonical `moot_fact_search` / `moot_fact_timeline` query (canonical
/// arguments such as `source_states`) honours the window through the
/// dispatcher: only facts whose event time is inside it come back, as the
/// help text promises. Two canonical facts are seeded on two filed memories,
/// one in 2020 and one in 2024.
#[test]
fn canonical_fact_queries_honour_the_window_through_the_dispatcher() {
    use locus_kit::fact_enumeration::FactCanonicalValueStore;
    use locus_kit::fact_query::KGFactCanonicalValue;
    use sha2::{Digest, Sha256};
    let session = session();
    let older = file(&session, "Ann lives in Lisbon.", "2020-01-15T10:00:00Z");
    let newer = file(&session, "Ann lives in Porto.", "2024-06-01T10:00:00Z");
    {
        let coordinator = session.coord.lock().unwrap();
        let handle = &session.default.handle;
        let estate = coordinator.estate_for(handle).unwrap();
        let storage = coordinator.inventory_snapshot_storage(handle).unwrap();
        storage.open(&FactCanonicalValueStore::schema_declaration()).unwrap();
        let shape = fact_extraction_kit::shape_catalog::FactShapeCatalog::shape_for_predicate("lives_in").unwrap().id;
        for (memory, city, filed_at) in [(&older, "Lisbon", 1_579_082_400_000_i64), (&newer, "Porto", 1_717_236_000_000)] {
            let drawer = estate.drawer_by_id(memory).unwrap().expect("filed memory");
            let mut fact = locus_kit::kg_fact::KGFact::new(format!("canonical-{city}"), "Ann".into(), "lives_in".into(),
                city.into(), drawer.id.clone(), filed_at);
            fact.evidence_quote = drawer.content.clone();
            fact.source_digest = format!("{:x}", Sha256::digest(drawer.content.as_bytes()));
            estate.add_kg_fact(&fact).unwrap();
            FactCanonicalValueStore::insert(storage.row_store().as_ref(), &fact.id, &KGFactCanonicalValue {
                template_payload: None, source_attribution_proof: None,
                catalog_id: fact_extraction_kit::shape_catalog::FactShapeCatalog::CATALOG_ID.into(),
                catalog_digest: fact_extraction_kit::shape_catalog::FactShapeCatalog::DIGEST.into(),
                shape_id: shape.into(), predicate_id: "lives_in".into(), value_type: "text".into(),
                normalized_value: city.into(), temporal_precision: None, assertion_kind: locus_kit::kg_fact_operational::KGAssertionKind::Asserted,
                polarity: "positive".into(), modality: "factual".into(), attribution: None, payload_version: 1,
            }).unwrap();
        }
    }
    let objects = |name: &str, mut arguments: BTreeMap<String, JsonValue>| {
        arguments.insert("source_states".into(), JsonValue::try_from(serde_json::json!(["current"])).unwrap());
        arguments.insert("predicates".into(), JsonValue::try_from(serde_json::json!(["lives_in"])).unwrap());
        let result = session.call(name, &arguments).expect("canonical fact read");
        assert_ne!(result["isError"], serde_json::json!(true), "{result}");
        let mut out: Vec<String> = data(&result)["facts"].as_array().map(|rows| rows.iter()
            .filter_map(|f| f["object"].as_str().map(str::to_owned)).collect()).unwrap_or_default();
        out.sort();
        out
    };
    assert_eq!(objects("moot_fact_search", args![]), vec!["Lisbon".to_owned(), "Porto".to_owned()], "both facts without a window");
    assert_eq!(objects("moot_fact_search", args!["start_date" => "2022-01-01"]), vec!["Porto".to_owned()]);
    assert_eq!(objects("moot_fact_search", args!["end_date" => "2021-01-01"]), vec!["Lisbon".to_owned()]);
    assert_eq!(objects("moot_fact_timeline", args!["subject" => "Ann", "start_date" => "2024-06-01", "end_date" => "2024-06-01"]),
        vec!["Porto".to_owned()]);
}
