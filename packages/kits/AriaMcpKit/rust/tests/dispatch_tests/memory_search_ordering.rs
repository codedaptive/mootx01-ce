// codechi:test rit
//! moot_memory_search: ordering argument, the no-results hint, and control-line order.

use std::collections::BTreeMap;

use crate::test_support::SelectedV2Session;
use crate::dispatch_support::{args, is_success, selected_data};
use super::support::{file_one_memory, file_one_memory_v2};

use aria_mcp::{
    estate_registry::EstateRegistry,
};
use serving_lib::{JSONRPCErrorCode, JsonValue};

// ordering="byRelevanceDesc" is accepted and routes to scored recall.
//
// "byRelevanceDesc" is public API, so the ARIA surface keeps accepting it as a
// compatibility input; LocusKit's Ordering enum has no byRelevanceDesc case.
//   - The request is routed to the scored recall path (recall_scored/unionBest).
//   - The results are relevance-ordered because scoring drives the final order.
//
// These tests prove:
//   1. ordering="byRelevanceDesc" succeeds and returns scored results.
//   2. ordering="byRelevanceDesc" on an empty estate succeeds with 0 hits.
//   3. Other orderings (byEventTimeDesc, byRoomAsc) still succeed.
//   4. Unknown orderings return invalidParams transport fault.
//   5. A search with results carries no no-results hint.
//   6. The discrimination control line precedes the degraded control line.

#[test]
fn memory_search_ordering_by_relevance_desc_succeeds_and_finds_memory() {
    // ordering="byRelevanceDesc" routes to the scored recall path and returns results.
    // _bare: controlled estate — the search-count assertion counts only this
    // memory, not the 7 seeded AI_Charter_Hint drawers a full provision adds.
    let registry = EstateRegistry::new_inmemory_bare();
    file_one_memory(&registry, "ordering-relevance-desc-test content", "lab/notes");
    let session = SelectedV2Session::new(registry);

    let result = session.call(
        "moot_memory_search",
        &args!["query" => "ordering-relevance-desc-test", "ordering" => "byRelevanceDesc"],
    )
    .expect("ordering=byRelevanceDesc must not throw transport fault");
    assert!(
        is_success(&result),
        "ordering=byRelevanceDesc must return isError:false; got: {result:?}"
    );
    assert!(
        selected_data(&result)["results"].as_array().is_some_and(|rows| rows.len() == 1),
        "byRelevanceDesc must find the filed memory; got: {result:?}"
    );
    // The scored path is proven by the S1 row's structured `score` field.
    assert!(
        selected_data(&result)["results"][0]["score"].is_number(),
        "byRelevanceDesc must route through recall_scored (structured score expected); got: {result:?}"
    );
}

#[test]
fn memory_search_ordering_by_relevance_desc_on_empty_estate_succeeds() {
    // An empty estate with ordering="byRelevanceDesc" must return isError:false
    // with 0 hits — not an invalidParams error.
    // _bare: a genuinely empty estate (no seeded wing/hint drawers) — this test
    // asserts byRelevanceDesc on an EMPTY estate returns 0 hits without error.
    let session = SelectedV2Session::new(EstateRegistry::new_inmemory_bare());

    let result = session.call(
        "moot_memory_search",
        &args!["query" => "any-query", "ordering" => "byRelevanceDesc"],
    )
    .expect("ordering=byRelevanceDesc on empty estate must not throw");
    assert!(
        is_success(&result),
        "ordering=byRelevanceDesc on empty estate must be isError:false; got: {result:?}"
    );
    assert!(
        selected_data(&result)["results"].as_array().is_some_and(Vec::is_empty),
        "empty estate must return 0 memories; got: {result:?}"
    );
}

#[test]
fn memory_search_ordering_by_event_time_desc_still_succeeds() {
    // byEventTimeDesc must keep succeeding.
    let registry = EstateRegistry::new_inmemory();
    file_one_memory(&registry, "ordering-by-capture-time-desc-test", "lab");
    let session = SelectedV2Session::new(registry);

    let result = session.call(
        "moot_memory_search",
        &args!["query" => "ordering-by-capture-time-desc-test", "ordering" => "byEventTimeDesc"],
    )
    .expect("ordering=byEventTimeDesc must not throw");
    assert!(is_success(&result), "byEventTimeDesc must succeed; got: {result:?}");
}

#[test]
fn memory_search_ordering_by_room_asc_still_succeeds() {
    // byRoomAsc must keep succeeding.
    let registry = EstateRegistry::new_inmemory();
    file_one_memory(&registry, "ordering-by-room-asc-test", "lab/asc");
    let session = SelectedV2Session::new(registry);

    let result = session.call(
        "moot_memory_search",
        &args!["query" => "ordering-by-room-asc-test", "ordering" => "byRoomAsc"],
    )
    .expect("ordering=byRoomAsc must not throw");
    assert!(is_success(&result), "byRoomAsc must succeed; got: {result:?}");
}

#[test]
fn memory_search_unknown_ordering_returns_invalid_params() {
    // An unknown ordering value must be rejected with invalidParams so the
    // accept-list stays narrow. This must NOT silently succeed.
    let session = SelectedV2Session::new(EstateRegistry::new_inmemory());

    let err = session.call(
        "moot_memory_search",
        &args!["query" => "test", "ordering" => "byMagicOrder"],
    )
    .expect_err("unknown ordering must produce transport fault");
    assert_eq!(
        err.code,
        JSONRPCErrorCode::INVALID_PARAMS,
        "unknown ordering must be INVALID_PARAMS; got code {}",
        err.code
    );
}

/// moot_memory_search with results must NOT emit the "no memories matched"
/// coaching hint.
///
/// The coaching engine gates on "found 0 candidate memories" (not the substring
/// "0 memory"), so this test pins that gate.
#[test]
fn memory_search_with_results_does_not_emit_a_no_results_hint() {
    let registry = EstateRegistry::new_inmemory_bare();
    let session = SelectedV2Session::new(registry);
    file_one_memory_v2(&session, "coaching-positive-control juniper", "coach-room");

    let result = session.call(
        "moot_memory_search",
        &args!["query" => "coaching-positive-control juniper"],
    ).expect("successful selected search must render a receipt");
    assert!(is_success(&result), "search must succeed: {result:?}");
    assert!(!selected_data(&result)["results"].as_array().expect("results").is_empty(),
        "positive control must return a real row: {result:?}");
    assert!(result["structuredContent"]["hint"].is_null(),
        "a search with results must not carry the no-results hint: {result:?}");
}

/// When both the discrimination line (explain:true) and the degradation line
/// (door=rrf → unionBest.rrf) appear in the same response, "discrimination:"
/// MUST appear before "retrieval: degraded".
///
/// Index comparison on the two substrings, not two independent contains() checks.
/// Two contains() checks cannot detect a swap; comparing the two byte offsets can.
///
/// Emission order: discrimination, under explain:true, precedes the
/// retrieval: degraded line (see `v2/core_memory/execute_memory_search_under.rs`).
#[test]
fn memory_search_control_line_order_discrimination_before_degraded() {
    use aria_mcp::dispatcher::Dispatcher;
    use serving_lib::JSONRPCRequest;
    use serde_json::json;

    let registry = EstateRegistry::new_inmemory();
    // Six memories are needed so the locus-rank slope is narrow enough to fire
    // discrimination with door:rrf's raw scoring path.
    //
    // Mechanics: without a registered corpus, only the locus lane fires.
    // Locus rank scores are (K-idx)/K (linearly decreasing). normalize_finals
    // min-max scales them to [0, 1]; with N hits the normalized step is
    // 1/(N-1) and top_gap = 1/(N-1). RecallDiscrimination::classify emits
    // Medium/Low only when top_gap < HIGH_MARGIN (0.25), i.e. N-1 > 4,
    // i.e. N ≥ 6. With N=3 the normalized top_gap is 0.5 → High → silent.
    let seed = "ctrl-order-test seed equal";
    for _ in 0..6 {
        file_one_memory(&registry, seed, "lab/notes");
    }

    // Move registry into the v2 Dispatcher after seeding.
    let dispatcher = Dispatcher::new(registry, "test", "test", "test", None);
    let request = JSONRPCRequest::decode(&serving_lib::JsonValue::try_from(json!({
        "jsonrpc": "2.0", "id": 1, "method": "tools/call",
        "params": {
            "name": "moot_memory_search",
            "arguments": {
                "query": "ctrl-order-test",
                "explain": true,
                "door": "rrf"
            }
        }
    })).unwrap())
    .expect("request decode must succeed");
    let response = serde_json::from_slice::<serde_json::Value>(&dispatcher.handle(&request).encoded())
        .expect("response serialize must succeed");

    assert!(
        response["result"]["isError"] == json!(false),
        "explain:true + door=rrf on a seeded estate must succeed; got: {response:?}"
    );
    let text = response["result"]["content"][0]["text"].as_str().unwrap_or("");

    // Both control lines must be present; if either is missing the underlying
    // emission logic regressed independently of ordering.
    let disc_pos = text.find("discrimination:").unwrap_or_else(|| {
        panic!("discrimination: must appear in compact text; got: {text}")
    });
    let degrad_pos = text.find("retrieval: degraded").unwrap_or_else(|| {
        panic!("retrieval: degraded must appear in compact text; got: {text}")
    });

    // Index comparison: discrimination: must precede retrieval: degraded.
    // A swap of the two emission blocks passes both contains() checks but
    // fails this comparison.
    assert!(
        disc_pos < degrad_pos,
        "discrimination: must appear before retrieval: degraded — \
         emission order must match execute_memory_search_under.rs; \
         disc_pos={disc_pos}, degrad_pos={degrad_pos}; text: {text}"
    );
}
