// codechi:test rit
//! The in-memory estate wires semantic recall: a Corpus is registered and
//! capture then search goes through the BM25/vector lanes.

use std::collections::BTreeMap;

use crate::test_support;
use test_support::SelectedV2Session;

use aria_mcp::{
    estate_registry::EstateRegistry,
};
use serving_lib::JsonValue;

use super::support::is_success;

// ---------------------------------------------------------------------------
// 3. In-memory estate wires semantic recall (all-backends policy)
// ---------------------------------------------------------------------------

/// Confirm the in-memory estate (default when neither env var is set) has a
/// Corpus registered and that impatient capture → search works through the
/// BM25/vector lane. This proves the all-backends semantic recall wiring:
/// no dark lanes on any backend.
#[test]
fn inmemory_semantic_recall_is_wired() {
    let session = SelectedV2Session::new(EstateRegistry::new_inmemory());

    // Verify the coordinator has a corpus registered for the default handle.
    // In-memory wiring uses a second InMemoryStorage handle dedicated to the
    // Corpus + VectorStore tables — disjoint from the LocusKit DrawerStore tables.
    let coord = session.coord.lock().unwrap();
    assert!(
        coord.has_corpus(&session.default.handle),
        "in-memory estate must have a Corpus registered (all-backends semantic recall wiring)"
    );
    drop(coord);

    // Impatient capture → search via BM25 lane must return the content.
    let capture_args = args![
        "content" => "heron standing in shallow water marshland",
        "subject" => "heron standing in shallow water marshland",
        "location" => "memories/birds",
        "impatient" => true,
    ];
    let capture_result = session.call("moot_file_memory", &capture_args)
        .expect("moot_file_memory dispatch must not fail");
    assert!(is_success(&capture_result), "got: {capture_result:?}");

    // Search via BM25 — the Corpus is registered so the BM25 lane is live.
    let search_args = args![
        "query" => "heron water marshland",
        "scoring" => "rrf",
    ];
    let search_result = session.call("moot_memory_search", &search_args)
        .expect("moot_memory_search dispatch must not fail");
    assert!(is_success(&search_result), "got: {search_result:?}");

    let rows = search_result["structuredContent"]["data"]["results"]
        .as_array()
        .expect("selected-v2 search rows");
    assert!(rows.iter().any(|row| row["subject"].as_str().unwrap_or("").contains("heron")),
        "search result should contain captured subject; got: {search_result}");
}
