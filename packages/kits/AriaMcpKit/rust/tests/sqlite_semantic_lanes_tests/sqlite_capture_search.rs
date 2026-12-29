// codechi:test rit
//! SQLite capture then search at the MCP dispatch surface: the impatient
//! inline path and the regular encode-queue path.

use std::collections::BTreeMap;

use crate::test_support;
use test_support::SelectedV2Session;

use aria_mcp::{
    estate_registry::EstateRegistry,
};
use serving_lib::JsonValue;

use super::support::{is_success, temp_sqlite_path};

// ---------------------------------------------------------------------------
// 1. Impatient capture → search (SQLite, MCP dispatch surface)
// ---------------------------------------------------------------------------

/// Prove the full capture→search path at the MCP dispatch surface for the
/// SQLite-backed estate: impatient write inlines into the Corpus, so a search
/// immediately after capture returns the content without any drain wait.
///
/// This is the primary e2e proof that the semantic lanes are LIVE from the
/// first capture on a SQLite registry estate.
#[test]
fn sqlite_impatient_capture_then_search_returns_result() {
    // The config override sets a process fallback read by every registry constructor.
    if crate::reexec::run_in_child() {
        return;
    }

    let (_scratch, path) = temp_sqlite_path("impatient_e2e");
    let session = SelectedV2Session::new(
        EstateRegistry::new_sqlite(&path, "test-owner")
            .expect("new_sqlite must succeed on a fresh path"),
    );

    // File a memory using impatient mode — inlines directly into the Corpus.
    let capture_args = args![
        "content" => "the kingfisher dives from a willow branch",
        "subject" => "the kingfisher dives from a willow branch",
        "location" => "memories/birds",
        "impatient" => true,
    ];
    let capture_result = session.call("moot_file_memory", &capture_args)
        .expect("moot_file_memory dispatch must not fail");
    assert!(
        is_success(&capture_result),
        "impatient moot_file_memory should succeed; got: {capture_result:?}"
    );

    // Search for the captured content by a keyword from the body.
    // Because the Corpus is registered (SQLite backend, `wire_sqlite_semantic_recall`),
    // recall_scored routes through the BM25 lane and finds the drawer.
    let search_args = args![
        "query" => "kingfisher willow",
        "scoring" => "rrf",
    ];
    let search_result = session.call("moot_memory_search", &search_args)
        .expect("moot_memory_search dispatch must not fail");
    assert!(
        is_success(&search_result),
        "moot_memory_search should succeed; got: {search_result:?}"
    );

    let rows = search_result["structuredContent"]["data"]["results"]
        .as_array()
        .expect("selected-v2 search rows");
    assert!(rows.iter().any(|row| row["subject"].as_str().unwrap_or("").contains("kingfisher")),
        "search result should contain captured subject; got: {search_result}");
}

// ---------------------------------------------------------------------------
// 2. Regular capture → drain → search (SQLite, MCP dispatch surface)
// ---------------------------------------------------------------------------

/// Prove the regular write path (encode-queue drain) at the MCP dispatch
/// surface for the SQLite-backed estate: regular write enqueues a job, drain
/// processes it into the Corpus, then search returns the content.
#[test]
fn sqlite_regular_capture_drain_then_search_returns_result() {
    // The config override sets a process fallback read by every registry constructor.
    if crate::reexec::run_in_child() {
        return;
    }

    let (_scratch, path) = temp_sqlite_path("regular_e2e");
    let session = SelectedV2Session::new(
        EstateRegistry::new_sqlite(&path, "test-owner")
            .expect("new_sqlite must succeed on a fresh path"),
    );

    // Regular (non-impatient) capture — enqueues a job to the encode queue.
    let capture_args = args![
        "content" => "the osprey circles above the reservoir",
        "subject" => "the osprey circles above the reservoir",
        "location" => "memories/birds",
    ];
    let capture_result = session.call("moot_file_memory", &capture_args)
        .expect("moot_file_memory dispatch must not fail");
    assert!(
        is_success(&capture_result),
        "regular moot_file_memory should succeed; got: {capture_result:?}"
    );

    {
        let mut coord = session.coord.lock().unwrap();
        coord
            .await_encode_drain(&session.default.handle)
            .expect("await_encode_drain must succeed");
    }

    // Search for the captured content.
    let search_args = args![
        "query" => "osprey reservoir",
        "scoring" => "rrf",
    ];
    let search_result = session.call("moot_memory_search", &search_args)
        .expect("moot_memory_search dispatch must not fail");
    assert!(
        is_success(&search_result),
        "moot_memory_search should succeed; got: {search_result:?}"
    );

    let rows = search_result["structuredContent"]["data"]["results"]
        .as_array()
        .expect("selected-v2 search rows");
    assert!(rows.iter().any(|row| row["subject"].as_str().unwrap_or("").contains("osprey")),
        "search result should contain captured subject; got: {search_result}");
}
