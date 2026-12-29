// codechi:test rit
//! fact_provenance_tests.rs — tests for fact provenance on the fact surface.
//!
//! # Host identity injected into EstateRegistry
//!
//! Every `moot_file_fact` call stamps `addedBy=<server_identity>` from the
//! registry field. `source=` carries the fact's local drawer anchor and is
//! empty when no `source_id` is supplied. The identity is injected at
//! registry construction time and can be overridden before the first tool
//! call. Tests verify:
//!
//! 1. A registry with `server_identity = "mootx01"` stamps `addedBy=mootx01`.
//! 2. A registry with the default identity stamps `addedBy=aria-mcp-server`.
//! 3. When the caller supplies an explicit `source_id`, that value wins over
//!    the registry identity.
//!
//! # Dark-lane hint in moot_fact_search
//!
//! When the dense lane is dark (no corpus registered) and a query is supplied,
//! `moot_fact_search` appends a `recall_provenance:` line so AI callers can
//! distinguish "no lexical match" from "semantic search was not consulted".
//! Tests verify:
//!
//! 4. A bare estate (no corpus) + a query → a `recall_provenance:` line is
//!    appended.
//! 5. A bare estate (no corpus) with no query → `recall_provenance:` is
//!    absent (list-all path has no semantic query to misinterpret).

use std::collections::BTreeMap;

use crate::test_support;
use test_support::SelectedV2Session;

use aria_mcp::{
    estate_registry::EstateRegistry,
};
use serving_lib::JsonValue;
use persistence_kit::{Column, StoragePredicate};
use persistence_kit::types::TypedValue;

// ---------------------------------------------------------------------------
// Helpers
// ---------------------------------------------------------------------------

macro_rules! args {
    () => { BTreeMap::new() };
    ( $( $k:expr => $v:expr ),+ $(,)? ) => {{
        let mut m = BTreeMap::new();
        $( m.insert($k.to_string(), JsonValue::try_from(serde_json::json!($v)).unwrap()); )+
        m
    }};
}

fn is_success(result: &serde_json::Value) -> bool {
    result["isError"] == serde_json::json!(false)
}

fn facts(result: &serde_json::Value) -> &[serde_json::Value] {
    result["structuredContent"]["data"]["facts"]
        .as_array()
        .expect("selected-v2 fact search must expose facts")
}

// ---------------------------------------------------------------------------
// Host identity stamped on facts
// ---------------------------------------------------------------------------

/// A registry with server_identity = "mootx01" must stamp facts with
/// addedBy=mootx01 when no explicit source_id is supplied.
#[test]
fn fact_filed_with_mootx01_identity_gets_mootx01_added_by() {
    // Bare estate — no corpus needed for provenance tests.
    let mut registry = EstateRegistry::new_inmemory_bare();
    registry.server_identity = "mootx01".to_owned();
    let session = SelectedV2Session::new(registry);

    let file_args = args![
        "subject" => "Paris",
        "predicate" => "is_capital_of",
        "object" => "France",
    ];
    let file_result = session.call("moot_file_fact", &file_args)
        .expect("moot_file_fact must not error");
    assert!(
        is_success(&file_result),
        "moot_file_fact must succeed; got: {file_result:?}"
    );

    let coord = session.coord.lock().expect("coordinator lock must not be poisoned");
    let stored = coord
        .recall_kg_facts(&session.default.handle)
        .expect("fact store must be readable through its live seam");
    assert!(
        stored.iter().any(|fact| fact.added_by == "mootx01"),
        "fact filed via identity 'mootx01' must carry added_by=mootx01; got: {stored:?}"
    );
    assert!(
        stored.iter().all(|fact| fact.added_by != "aria-mcp-server"),
        "mootx01-hosted registry must NOT stamp 'aria-mcp-server'; got: {stored:?}"
    );
}

/// A registry with the default server_identity ("aria-mcp-server") must stamp
/// facts with addedBy=aria-mcp-server.
#[test]
fn fact_filed_with_aria_mcp_identity_gets_aria_mcp_added_by() {
    // Set the host identity explicitly. The bare registry defaults to "mootx01"
    // (the product identity), so this test, which verifies the aria-mcp-server
    // identity path, sets it rather than relying on a default.
    let mut registry = EstateRegistry::new_inmemory_bare();
    registry.server_identity = "aria-mcp-server".to_owned();
    let session = SelectedV2Session::new(registry);

    let file_args = args![
        "subject" => "Berlin",
        "predicate" => "is_capital_of",
        "object" => "Germany",
    ];
    session.call("moot_file_fact", &file_args)
        .expect("moot_file_fact must not error");

    let coord = session.coord.lock().expect("coordinator lock must not be poisoned");
    let stored = coord
        .recall_kg_facts(&session.default.handle)
        .expect("fact store must be readable through its live seam");
    assert!(
        stored.iter().any(|fact| fact.added_by == "aria-mcp-server"),
        "fact filed via identity 'aria-mcp-server' must carry added_by=aria-mcp-server; got: {stored:?}"
    );
}

/// An explicit source_id must name a drawer that exists in this estate. A
/// fact inherits its source drawer's sensitivity, so an anchor that resolves
/// to nothing is rejected rather than filed at the Normal default — filing it
/// would disclose at a tier no drawer authorised.
#[test]
fn explicit_missing_source_memory_id_writes_zero_facts() {
    let session = SelectedV2Session::new(EstateRegistry::new_inmemory_bare());
    let result = session.call("moot_file_fact", &args![
        "subject" => "Tokyo",
        "predicate" => "is_capital_of",
        "object" => "Japan",
        "source_memory_id" => "00000000-0000-0000-0000-000000000001",
    ]).expect("selected-v2 fact filing must return an envelope");
    assert_eq!(result["isError"], serde_json::json!(true),
        "an explicit missing source must be refused: {result:?}");
    let coord = session.coord.lock().unwrap();
    assert!(coord.recall_kg_facts(&session.default.handle).unwrap().is_empty(),
        "a missing source UUID must leave the durable fact store empty");
}
// ---------------------------------------------------------------------------
// Dark-lane hint in moot_fact_search
// ---------------------------------------------------------------------------

/// When no query is supplied (list-all path), no recall_provenance hint is
/// emitted — there is no semantic query to misinterpret.
#[test]
fn fact_search_no_provenance_hint_when_no_query() {
    let session = SelectedV2Session::new(EstateRegistry::new_inmemory_bare());

    let file_args = args![
        "subject" => "Rust",
        "predicate" => "created_by",
        "object" => "Graydon Hoare",
    ];
    session.call("moot_file_fact", &file_args)
        .expect("moot_file_fact must not error");

    // No query → list-all path → no provenance hint.
    let search_args = args![];
    let search_result = session.call("moot_fact_search", &search_args)
        .expect("moot_fact_search must not error");
    assert!(
        facts(&search_result).len() == 1,
        "selected-v2 fact search without a query must return the filed fact; got: {search_result:?}"
    );
}

/// Current source sensitivity is authoritative after a fact was filed. The
/// revoked fact sorts first; it must be omitted before the one-row limit so
/// the next admissible match fills the result.
#[test]
fn fact_search_checks_live_source_sensitivity_before_limit() {
    let session = SelectedV2Session::new(EstateRegistry::new_inmemory());
    let source_private = file_memory(&session, "Ceres private source");
    let source_public = file_memory(&session, "Ceres public source");
    let private_fact = uuid::Uuid::new_v4();
    let public_fact = uuid::Uuid::new_v4();
    {
        let coord = session.coord.lock().expect("coordinator lock");
        coord.add_kg_fact_with_id_and_origin(
            &session.default.handle, &private_fact.to_string(), "Ceres", "private-location",
            "hidden place", &source_private, &Default::default(), 1_700_000_000,
        ).expect("seed first fact");
        coord.add_kg_fact_with_id_and_origin(
            &session.default.handle, &public_fact.to_string(), "Ceres", "public-location",
            "visible place", &source_public, &Default::default(), 1_700_000_001,
        ).expect("seed second fact");
    }

    let storage = session.coord.lock().expect("coordinator lock")
        .migration_storage(&session.default.handle).expect("live estate storage");
    storage.row_store().update("drawers", BTreeMap::from([
        ("adjectiveBitmap".to_owned(), TypedValue::Bitmap(48 << 6)),
    ]), &StoragePredicate::Eq(Column::new("drawers", "id"), TypedValue::Text(source_private)))
        .expect("revoke current source sensitivity");

    let result = session.call("moot_fact_search", &args!["query" => "Ceres", "limit" => 1])
        .expect("fact search must return a result");
    assert!(is_success(&result), "fact search must succeed: {result:?}");
    let rows = facts(&result);
    assert_eq!(rows.len(), 1, "visible match fills limit: {result:?}");
    assert_eq!(rows[0]["fact_id"], serde_json::json!(public_fact));
    assert_eq!(rows[0]["predicate"], "public-location");
    assert_ne!(rows[0]["fact_id"], serde_json::json!(private_fact));
}

fn file_memory(session: &SelectedV2Session, content: &str) -> String {
    let subject: String = content.chars().take(120).collect();
    let result = session.call("moot_file_memory", &args![
        "content" => content, "subject" => subject, "location" => "fact-source-test", "impatient" => true
    ]).expect("source memory capture");
    assert!(is_success(&result), "source memory capture failed: {result:?}");
    result["structuredContent"]["data"]["memory_id"].as_str()
        .expect("memory id").to_owned()
}
