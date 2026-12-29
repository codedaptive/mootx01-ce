// codechi:test rit
use std::collections::BTreeMap;
use crate::test_support;
use test_support::SelectedV2Session;
use serving_lib::JsonValue;
use aria_mcp::estate_registry::EstateRegistry;

// MARK: - §7 Encode drain — production wiring
//
// Force-tests that regular-mode captures become BM25/vector indexed in
// production. The encode pipeline lives in CorpusKit (a Corpus self-drains
// via its own background worker); these tests drive it to completion with the
// await_encode_drain barrier.
//
// Test list:
//   AG-16: regular capture + drain → BM25 recall FINDS the drawer
//   AG-17: impatient mode is inline-indexed, with no drain wait
//   AG-19: multiple regular captures all searchable after the drain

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

fn search_results(result: &serde_json::Value) -> &[serde_json::Value] {
    result["structuredContent"]["data"]["results"]
        .as_array()
        .expect("selected-v2 search must expose results")
}

/// AG-16: Regular-mode capture → drain → BM25 recall finds the drawer.
///
/// This is the load-bearing test for the dual-path intake: a regular
/// `moot_file_memory` (default mode) enqueues the drawer onto the Corpus ingest
/// queue, and once the Corpus drain worker has ingested it (awaited here via
/// await_encode_drain) the drawer becomes BM25/vector searchable. The encode
/// pipeline lives in CorpusKit (a Corpus self-drains). The foreground drain
/// worker polls on a ~15 ms cadence.
#[test]
fn ag16_regular_capture_becomes_bm25_searchable_after_drain() {
    let session = SelectedV2Session::new(EstateRegistry::new_inmemory());

    // Regular (non-impatient) capture — enqueues a job to the encode queue.
    // The drawer is stored but NOT yet BM25/vector indexed at this point.
    let capture_result = session.call(
        "moot_file_memory",
        &args!["content" => "flamingo wades through brackish water estuary",
               "subject" => "flamingo wades through brackish estuary water",
               "location" => "memories/birds"],
    ).expect("moot_file_memory must succeed");
    assert!(is_success(&capture_result), "regular capture should succeed; got: {capture_result:?}");

    // The pre-drain state is not asserted here; the proof is the search below,
    // which runs after the drain.

    // Drain the Corpus ingest queue to completion. The encode pipeline lives in
    // CorpusKit: a Corpus self-drains via its own background worker. The governor
    // does not pump the queue; await_encode_drain is the deterministic barrier
    // that pumps it to empty and confirms both frontiers clear.
    {
        let handle = session.default.handle;
        session
            .coord
            .lock()
            .expect("coordinator lock")
            .await_encode_drain(&handle)
            .expect("await_encode_drain");
    }

    // BM25 recall finds the drawer — the semantic lane is lit.
    let search_result = session.call(
        "moot_memory_search",
        &args!["query" => "flamingo brackish estuary", "scoring" => "rrf"],
    ).expect("moot_memory_search must succeed");
    assert!(is_success(&search_result), "search must succeed; got: {search_result:?}");

    assert!(
        !search_results(&search_result).is_empty(),
        "BM25 recall must find the drawer after governor tick drains encode queue; got: {search_result:?}"
    );
}

/// AG-17: Impatient-mode capture is inline-indexed.
///
/// Impatient mode ingests the drawer into the Corpus INLINE before the
/// write returns. No encode queue job is enqueued; no governor tick is needed
/// for BM25 recall.
#[test]
fn ag17_impatient_capture_is_immediately_searchable_no_tick_needed() {
    let session = SelectedV2Session::new(EstateRegistry::new_inmemory());

    // Impatient capture — encodes inline before returning.
    let capture_result = session.call(
        "moot_file_memory",
        &args!["content" => "avocet probes mud at low tide estuary",
               "subject" => "avocet probes mud at low tide estuary",
               "location" => "memories/birds",
               "impatient" => true],
    ).expect("impatient moot_file_memory must succeed");
    assert!(is_success(&capture_result), "impatient capture should succeed; got: {capture_result:?}");

    // No governor tick — impatient mode encoded inline before returning.
    // BM25 recall must find the drawer IMMEDIATELY.
    let search_result = session.call(
        "moot_memory_search",
        &args!["query" => "avocet estuary tide", "scoring" => "rrf"],
    ).expect("moot_memory_search must succeed");
    assert!(is_success(&search_result), "search must succeed; got: {search_result:?}");

    assert!(
        !search_results(&search_result).is_empty(),
        "impatient capture must be immediately BM25 searchable (no governor tick needed); got: {search_result:?}"
    );
}

/// AG-19: Multiple regular captures all become searchable after the drain.
///
/// Captures two drawers via regular mode (both enqueued onto the Corpus ingest
/// queue), drains to completion via await_encode_drain (the Corpus self-drains —
/// CorpusKit owns the encode pipeline), and asserts both are BM25 searchable.
#[test]
fn ag19_two_regular_captures_both_searchable_after_drain() {
    let session = SelectedV2Session::new(EstateRegistry::new_inmemory());

    // Capture two drawers via regular mode — both enqueued.
    session.call(
        "moot_file_memory",
        &args!["content" => "spoonbill sweeps bill through water feeding",
               "subject" => "spoonbill sweeps bill through water feeding",
               "location" => "memories/birds"],
    ).expect("capture 1 must succeed");

    session.call(
        "moot_file_memory",
        &args!["content" => "ibis probes soil with curved beak savanna",
               "subject" => "ibis probes soil with curved beak savanna",
               "location" => "memories/birds"],
    ).expect("capture 2 must succeed");

    // Drain the Corpus ingest queue to completion (deterministic barrier).
    {
        let handle = session.default.handle;
        session
            .coord
            .lock()
            .expect("coordinator lock")
            .await_encode_drain(&handle)
            .expect("await_encode_drain");
    }

    // Both drawers must now be BM25/vector searchable.
    let r_spoonbill = session.call(
        "moot_memory_search",
        &args!["query" => "spoonbill bill water", "scoring" => "rrf"],
    ).expect("moot_memory_search must succeed");
    assert!(is_success(&r_spoonbill));
    assert!(
        !search_results(&r_spoonbill).is_empty(),
        "spoonbill must be BM25 searchable after the drain; got: {r_spoonbill:?}"
    );

    let r_ibis = session.call(
        "moot_memory_search",
        &args!["query" => "ibis beak savanna", "scoring" => "rrf"],
    ).expect("moot_memory_search must succeed");
    assert!(is_success(&r_ibis));
    assert!(
        !search_results(&r_ibis).is_empty(),
        "ibis must be BM25 searchable after the drain; got: {r_ibis:?}"
    );
}
