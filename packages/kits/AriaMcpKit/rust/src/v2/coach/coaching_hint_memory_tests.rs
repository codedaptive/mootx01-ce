// codechi:test zit
//! `coaching_hint` on memory search and memory filing: the isError guard, the
//! long-query, zero-results and large-content triggers, and first match wins.
use crate::surface::SurfaceRequest;
use crate::v2::core_memory::V2SearchTarget;

use super::coaching_hint;
use super::test_support::{empty_results_result, error_result, file_request, search_request, success_result};

// -----------------------------------------------------------------------
// isError guard
// -----------------------------------------------------------------------

/// A coaching hint must never attach to an isError:true result.
/// The guard fires before any trigger check so the request type is irrelevant.
#[test]
fn is_error_guard_returns_none_regardless_of_trigger() {
    // Long-query request would trigger a hint on a success result.
    let long_query: String = "a".repeat(201);
    let request = SurfaceRequest::MemorySearch(search_request(
        V2SearchTarget::Query(long_query),
    ));
    let result = error_result("deliberate test error");
    assert!(
        coaching_hint(&request, &result).is_none(),
        "coaching_hint must return None for isError:true regardless of the trigger"
    );
}

// -----------------------------------------------------------------------
// moot_memory_search — long-query trigger
// -----------------------------------------------------------------------

#[test]
fn memory_search_long_query_hint_fires() {
    let long_query: String = "x".repeat(201);
    let request = SurfaceRequest::MemorySearch(search_request(
        V2SearchTarget::Query(long_query),
    ));
    let result = success_result("memory search");
    let hint = coaching_hint(&request, &result)
        .expect("long-query must produce a hint");
    assert!(
        hint.contains("200 characters") || hint.contains("shorter"),
        "long-query hint must mention the 200-character threshold; got: {hint:?}"
    );
}

#[test]
fn memory_search_short_query_no_results_no_long_query_hint() {
    // Short query — zero results are what trigger the hint, not the query length.
    let request = SurfaceRequest::MemorySearch(search_request(
        V2SearchTarget::Query("short".to_owned()),
    ));
    let result = empty_results_result();
    let hint = coaching_hint(&request, &result)
        .expect("zero-results must produce a hint");
    assert!(
        hint.contains("No memories matched") || hint.contains("moot_file_memory"),
        "zero-results hint must guide toward filing content; got: {hint:?}"
    );
}

// -----------------------------------------------------------------------
// moot_file_memory — large-content trigger
// -----------------------------------------------------------------------

#[test]
fn file_memory_large_content_hint_fires() {
    let large: String = "y".repeat(4001);
    let request = SurfaceRequest::FileMemory(file_request(&large));
    let result = success_result("filed memory");
    let hint = coaching_hint(&request, &result)
        .expect("large-content must produce a hint");
    assert!(
        hint.contains("4,000") || hint.contains("splitting"),
        "large-content hint must mention 4,000 characters or splitting; got: {hint:?}"
    );
}

// -----------------------------------------------------------------------
// First-match-wins
// -----------------------------------------------------------------------

/// Long query with zero results: the long-query trigger is listed first in
/// the match and must fire. The zero-results trigger must not fire.
#[test]
fn first_match_wins_long_query_over_zero_results() {
    let long_query: String = "z".repeat(201);
    let request = SurfaceRequest::MemorySearch(search_request(
        V2SearchTarget::Query(long_query),
    ));
    // Empty results — would trigger zero-results if long-query didn't fire first.
    let result = empty_results_result();
    let hint = coaching_hint(&request, &result)
        .expect("a hint must fire (long-query trigger first)");
    // Must be the long-query hint, not zero-results.
    assert!(
        hint.contains("200 characters") || hint.contains("shorter"),
        "first-match must be the long-query hint; got: {hint:?}"
    );
    assert!(
        !hint.contains("No memories matched"),
        "zero-results hint must NOT fire when long-query fires first; got: {hint:?}"
    );
}
