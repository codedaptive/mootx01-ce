// codechi:test rit
//! The §12.5 triggers through the dispatcher: long query (T1), zero search results (T2), large content (T3), zero lens results (T4).

use aria_mcp::{dispatcher::Dispatcher, estate_registry::EstateRegistry};

use super::support::{call, hint_field, is_error, make_dispatcher, text};

// ---------------------------------------------------------------------------
// T1. moot_memory_search — long query triggers hint
// ---------------------------------------------------------------------------

/// Gate: a query longer than 200 Unicode scalars fires the §12.5 long-query
/// trigger. The "hint" key is present in structuredContent with the precision
/// coaching text.
#[test]
fn memory_search_long_query_triggers_hint() {
    let dispatcher = make_dispatcher();
    // 201 'a' characters — exactly one over the 200-scalar threshold.
    let long_query: String = "a".repeat(201);
    let response = call(
        &dispatcher,
        "moot_memory_search",
        serde_json::json!({ "query": long_query }),
    );

    // The result must be a success (long-query does not cause an error).
    assert!(
        !is_error(&response),
        "long-query must not produce an error result; got: {response}"
    );

    // structuredContent["hint"] must be present and match the exact text.
    let hint = hint_field(&response).unwrap_or_else(|| {
        panic!(
            "T1: structuredContent[\"hint\"] must be present for a >200-scalar query; \
             gate FAILS when coach.rs is not wired into the dispatcher and passes when it is wired.\nFull response: {response}"
        )
    });
    assert!(
        hint.contains("200 characters") || hint.contains("shorter"),
        "T1: hint text must mention the 200-character threshold; got: {hint:?}"
    );

    // content[0].text must also contain the "hint:" line.
    let body = text(&response);
    assert!(
        body.contains("\nhint:"),
        "T1: content[0].text must contain \"\\nhint:\" suffix; got: {body:?}"
    );
}

// ---------------------------------------------------------------------------
// T2. moot_memory_search — zero results trigger hint
// ---------------------------------------------------------------------------

/// Gate: a search on a bare in-memory estate (no charter hints) returns zero
/// results, which fires the §12.5 zero-results trigger (short query so the
/// long-query trigger is not active).
///
/// Uses new_inmemory_bare() to avoid the 7 charter-hint memories that the
/// standard new_inmemory() estate seeds; those would produce non-zero results.
#[test]
fn memory_search_zero_results_triggers_hint() {
    let dispatcher = Dispatcher::new(
        EstateRegistry::new_inmemory_bare(),
        "ARIA_MCP_Rust", "test", "test-serial", None,
    );
    // Short query — well under 200 scalars.
    let response = call(
        &dispatcher,
        "moot_memory_search",
        serde_json::json!({ "query": "xyzzy" }),
    );

    assert!(
        !is_error(&response),
        "T2: zero-results search must not produce an error; got: {response}"
    );

    let hint = hint_field(&response).unwrap_or_else(|| {
        panic!(
            "T2: structuredContent[\"hint\"] must be present when zero results are returned; \
             gate FAILS when coach.rs is not wired into the dispatcher.\nFull response: {response}"
        )
    });
    assert!(
        hint.contains("No memories matched") || hint.contains("moot_file_memory"),
        "T2: hint must guide toward filing content; got: {hint:?}"
    );

    let body = text(&response);
    assert!(
        body.contains("\nhint:"),
        "T2: content[0].text must contain \"\\nhint:\" suffix; got: {body:?}"
    );
}

// ---------------------------------------------------------------------------
// T3. moot_file_memory — large content triggers hint
// ---------------------------------------------------------------------------

/// Gate: filing a memory whose content exceeds 4,000 Unicode scalars fires the
/// §12.5 large-content trigger. The estate operation still succeeds; the hint
/// is attached to the success envelope.
#[test]
fn file_memory_large_content_triggers_hint() {
    let dispatcher = make_dispatcher();
    // 4001 characters — one over the 4,000-scalar threshold.
    let large_content: String = "x".repeat(4001);
    let response = call(
        &dispatcher,
        "moot_file_memory",
        serde_json::json!({
            "content": large_content,
            "subject": "Large content gate test.",
            "location": "default"
        }),
    );

    assert!(
        !is_error(&response),
        "T3: large-content file must not produce an error; got: {response}"
    );

    let hint = hint_field(&response).unwrap_or_else(|| {
        panic!(
            "T3: structuredContent[\"hint\"] must be present when content > 4,000 scalars; \
             gate FAILS when coach.rs is not wired into the dispatcher.\nFull response: {response}"
        )
    });
    assert!(
        hint.contains("4,000") || hint.contains("splitting"),
        "T3: hint must mention the 4,000-character threshold or splitting; got: {hint:?}"
    );

    let body = text(&response);
    assert!(
        body.contains("\nhint:"),
        "T3: content[0].text must contain \"\\nhint:\" suffix; got: {body:?}"
    );
}

// ---------------------------------------------------------------------------
// T4. Any lens — zero results trigger hint
// ---------------------------------------------------------------------------

/// Gate: moot_recall_precise on a bare in-memory estate (no charter hints)
/// returns zero results, firing the §12.5 any-lens zero-results trigger.
///
/// Uses new_inmemory_bare() because the standard estate has 7 charter-hint
/// memories that the lexical engine returns even for unrelated queries.
#[test]
fn recall_precise_zero_results_triggers_hint() {
    let dispatcher = Dispatcher::new(
        EstateRegistry::new_inmemory_bare(),
        "ARIA_MCP_Rust", "test", "test-serial", None,
    );
    let response = call(
        &dispatcher,
        "moot_recall_precise",
        serde_json::json!({ "query": "non existent query xyzzy" }),
    );

    assert!(
        !is_error(&response),
        "T4: zero-results recall must not produce an error; got: {response}"
    );

    let hint = hint_field(&response).unwrap_or_else(|| {
        panic!(
            "T4: structuredContent[\"hint\"] must be present when a lens returns zero results; \
             gate FAILS when coach.rs is not wired into the dispatcher.\nFull response: {response}"
        )
    });
    assert!(
        hint.contains("zero results") || hint.contains("adjusting") || hint.contains("moot_list_lenses"),
        "T4: hint must guide toward adjusting the query or checking available lenses; got: {hint:?}"
    );

    let body = text(&response);
    assert!(
        body.contains("\nhint:"),
        "T4: content[0].text must contain \"\\nhint:\" suffix; got: {body:?}"
    );
}
