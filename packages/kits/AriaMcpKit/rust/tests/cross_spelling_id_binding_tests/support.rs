//! Shared fixtures for the cross-spelling tests: the fixture UUIDs, a selected-v2
//! session, and helpers that plant Swift-spelled drawers, tunnels and facts.

use std::collections::BTreeMap;

use serving_lib::JsonValue;
use locus_kit::kg_fact::KGFact;
use locus_kit::tunnel::Tunnel;
use locus_kit::tunnel_operational::TunnelLifecycle;
use persistence_kit::{Column, StoragePredicate};
use persistence_kit::types::TypedValue;
use uuid::Uuid;

use crate::test_support::SelectedV2Session;

use aria_mcp::estate_registry::EstateRegistry;

// Fixture UUIDs. Each contains hex letters, so its uppercase and lowercase
// spellings differ; `plant_swift_drawer` asserts this before any call.
pub(super) const A: &str = "a1b2c3d4-e5f6-4a7b-8c9d-0e1f2a3b4c5d";
pub(super) const B: &str = "b2c3d4e5-f6a7-4b8c-9d0e-1f2a3b4c5d6e";
pub(super) const C: &str = "c3d4e5f6-a7b8-4c9d-8e0f-2a3b4c5d6e7f";
pub(super) const TUNNEL_1: &str = "d4e5f6a7-b8c9-4d0e-9f1a-3b4c5d6e7f80";
pub(super) const TUNNEL_2: &str = "e5f6a7b8-c9d0-4e1f-8a2b-4c5d6e7f8091";
pub(super) const MISSING: &str = "f6a7b8c9-d0e1-4f2a-9b3c-5d6e7f8091a2";

const UNAVAILABLE_MESSAGE: &str = "The requested mutation is unavailable in the selected estate.";

pub(super) fn is_success(result: &serde_json::Value) -> bool {
    result["isError"] == serde_json::json!(false)
}

pub(super) fn data(result: &serde_json::Value) -> &serde_json::Value {
    let data = &result["structuredContent"]["data"];
    assert!(data.is_object(), "selected-v2 result must carry structured data: {result}");
    data
}

pub(super) fn upper(lower: &str) -> String {
    lower.to_uppercase()
}

pub(super) fn session() -> SelectedV2Session {
    SelectedV2Session::new(EstateRegistry::new_inmemory())
}

/// File one memory through the wire and return its (Rust-spelled) id.
pub(super) fn file_seed(session: &SelectedV2Session) -> String {
    let result = session
        .call(
            "moot_file_memory",
            &args![
                "content" => "cross-spelling seed parent",
                "subject" => "cross-spelling seed",
                "location" => "Lab",
                "impatient" => true
            ],
        )
        .expect("seed file_memory must dispatch");
    assert!(is_success(&result), "seed file_memory must succeed: {result}");
    data(&result)["memory_id"].as_str().expect("seed memory_id").to_owned()
}

/// Insert a drawer stored under the uppercase (Swift) spelling of `lower`,
/// cloned from the seed so it has a real room parent. Returns the stored id.
pub(super) fn plant_swift_drawer(session: &SelectedV2Session, seed_id: &str, lower: &str, content: &str) -> String {
    let id = Uuid::parse_str(lower).expect("fixture UUID");
    assert_eq!(id.to_string(), lower, "fixture text must be the canonical lowercase spelling");
    let stored = id.to_string().to_uppercase();
    assert_ne!(stored, lower, "fixture UUID {lower} must contain a hex letter so the spelling matters");
    let store = &session.default.store;
    let seed = store.get_drawer(seed_id).expect("read seed").expect("seed exists");
    let mut drawer = seed.clone();
    drawer.id = stored.clone();
    drawer.lineage_id = Uuid::new_v4();
    drawer.content = content.to_owned();
    drawer.subject = Some(content.to_owned());
    store.add_drawer(&drawer, aria_mcp::dispatch::wall_now()).expect("insert Swift-spelled drawer");
    let read = store.get_drawer(&stored).expect("read planted drawer").expect("planted drawer exists");
    assert_eq!(read.id, stored, "the planted drawer is stored in the uppercase spelling");
    stored
}

/// The drawer stored under `stored_id`, read by its exact stored spelling.
pub(super) fn stored_drawer(session: &SelectedV2Session, stored_id: &str) -> locus_kit::drawer::Drawer {
    session.default.store.get_drawer(stored_id).expect("read drawer").expect("drawer exists")
}

/// Insert a tunnel with the given endpoint texts exactly as written.
pub(super) fn plant_tunnel(
    session: &SelectedV2Session,
    tunnel_id: &str,
    source: Option<&str>,
    target: Option<&str>,
    label: &str,
    lifecycle: TunnelLifecycle,
) -> Tunnel {
    let mut tunnel = Tunnel::new(
        tunnel_id.to_owned(),
        "Lab".to_owned(),
        "source".to_owned(),
        "Lab".to_owned(),
        "target".to_owned(),
        label.to_owned(),
        "test".to_owned(),
        aria_mcp::dispatch::wall_now(),
    );
    tunnel.source_drawer_id = source.map(str::to_owned);
    tunnel.target_drawer_id = target.map(str::to_owned);
    let tunnel = tunnel.with_lifecycle(lifecycle);
    session.default.store.add_tunnel(&tunnel).expect("add_tunnel must succeed");
    session.default.store.get_tunnel(tunnel_id).expect("read tunnel").expect("tunnel exists")
}

pub(super) fn assert_mutation_unavailable(result: &serde_json::Value) {
    assert_eq!(result["isError"], true, "review must be refused: {result}");
    let error = &result["structuredContent"]["error"];
    assert_eq!(error["code"], "mutation_unavailable", "refusal code: {result}");
    assert_eq!(error["message"], UNAVAILABLE_MESSAGE, "refusal message: {result}");
    assert_eq!(error["retryable"], false, "refusal retryable: {result}");
}

pub(super) fn plant_fact(session: &SelectedV2Session, source_id: &str) {
    let fact = KGFact::new(
        TUNNEL_2.to_owned(), "CrossSpellingFact".to_owned(), "cites".to_owned(),
        "source".to_owned(), source_id.to_owned(), 1_791_220_950_000,
    );
    session.default.store.add_kg_fact(&fact).expect("plant fact with exact source text");
}

pub(super) fn set_source_bitmap(session: &SelectedV2Session, stored_id: &str, bitmap: i64) {
    let storage = session.coord.lock().expect("coordinator lock")
        .migration_storage(&session.default.handle).expect("live estate storage");
    storage.row_store().update("drawers", BTreeMap::from([
        ("adjectiveBitmap".to_owned(), TypedValue::Bitmap(bitmap)),
    ]), &StoragePredicate::Eq(Column::new("drawers", "id"), TypedValue::Text(stored_id.to_owned())))
        .expect("set source bitmap below the surface");
}

pub(super) fn fact_search(session: &SelectedV2Session) -> serde_json::Value {
    let result = session.call("moot_fact_search", &args!["query" => "CrossSpellingFact"])
        .expect("fact_search must dispatch");
    assert!(is_success(&result), "fact_search must succeed: {result}");
    result
}

pub(super) const UPPER_EVENT: i64 = 1_791_220_950_000;

pub(super) fn set_drawer_value(session: &SelectedV2Session, stored_id: &str, column: &str, value: TypedValue) {
    session.default.store.storage().expect("live storage").row_store().update(
        "drawers", BTreeMap::from([(column.to_owned(), value)]),
        &StoragePredicate::Eq(Column::new("drawers", "id"), TypedValue::Text(stored_id.to_owned())),
    ).expect("change fixture drawer");
}

pub(super) fn plant_duplicate(session: &SelectedV2Session, template_id: &str, stored_id: &str) {
    let mut drawer = stored_drawer(session, template_id);
    drawer.id = stored_id.to_owned();
    drawer.lineage_id = Uuid::new_v4();
    drawer.event_time = UPPER_EVENT + 1_000;
    session.default.store.add_drawer(&drawer, UPPER_EVENT).expect("plant other stored copy");
    assert_eq!(stored_drawer(session, template_id).id, template_id, "first stored copy remains");
    assert_eq!(stored_drawer(session, stored_id).id, stored_id, "second stored copy exists independently");
}

pub(super) fn named_row<'a>(rows: &'a [serde_json::Value], key: &str, id: &str) -> &'a serde_json::Value {
    let row = rows.iter().find(|row|row[key].as_str().is_some_and(|text|text.eq_ignore_ascii_case(id)))
        .unwrap_or_else(||panic!("missing {id}: {rows:?}"));
    assert_eq!(row[key].as_str(), Some(id), "UUIDs on the wire remain canonical lowercase");
    row
}
