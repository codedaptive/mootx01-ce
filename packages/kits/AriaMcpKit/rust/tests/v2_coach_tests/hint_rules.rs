// codechi:test rit
//! Hint rules through the dispatcher: an error result carries no hint (T5), and the first matching trigger wins (T6).

use super::support::{call, hint_field, is_error, make_dispatcher, text};

// ---------------------------------------------------------------------------
// T5. isError carries no hint
// ---------------------------------------------------------------------------

/// Gate: a result with isError:true must NEVER carry a "hint" key in
/// structuredContent. Paired with a triggering success call that DOES carry the
/// key, so this test discriminates: the success call has the key and the error
/// call correctly omits it.
#[test]
fn is_error_result_carries_no_hint() {
    let dispatcher = make_dispatcher();

    // 1. Success path: long query fires the long-query hint.
    let long_query: String = "b".repeat(201);
    let success_response = call(
        &dispatcher,
        "moot_memory_search",
        serde_json::json!({ "query": long_query }),
    );
    assert!(
        !is_error(&success_response),
        "T5 setup: long-query must produce a success result"
    );
    assert!(
        hint_field(&success_response).is_some(),
        "T5: success path must carry structuredContent[\"hint\"]; \
         gate FAILS when coach.rs is not wired into the dispatcher.\nFull response: {success_response}"
    );

    // 2. Error path: moot_erase_memory with a non-existent memory ID produces
    //    an operational refusal (isError:true). No hint may be present.
    let response = call(
        &dispatcher,
        "moot_erase_memory",
        serde_json::json!({
            "memory_id": "aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaaa",
            "confirmation": true
        }),
    );
    assert!(
        is_error(&response),
        "T5: erase of non-existent memory must produce isError:true; got: {response}"
    );
    assert!(
        hint_field(&response).is_none(),
        "T5: isError:true result must NOT carry structuredContent[\"hint\"]; got: {response}"
    );
    // Also: the content text must not contain a "hint:" line on an error result.
    let body = text(&response);
    assert!(
        !body.contains("\nhint:"),
        "T5: content text of an error result must not contain a hint line; got: {body:?}"
    );
}

// ---------------------------------------------------------------------------
// T6. First-match-wins
// ---------------------------------------------------------------------------

/// Gate: a query over 200 scalars on a fresh estate would satisfy BOTH the
/// long-query trigger AND the zero-results trigger. §12.5 specifies first-match-
/// wins. The long-query trigger is listed first and must be the one that fires.
/// Only one "hint:" line may appear in the text.
#[test]
fn first_match_wins_long_query_beats_zero_results() {
    let dispatcher = make_dispatcher();
    let long_query: String = "c".repeat(201);
    let response = call(
        &dispatcher,
        "moot_memory_search",
        serde_json::json!({ "query": long_query }),
    );

    assert!(
        !is_error(&response),
        "T6: long query on fresh estate must not produce an error; got: {response}"
    );

    let hint = hint_field(&response).unwrap_or_else(|| {
        panic!(
            "T6: structuredContent[\"hint\"] must be present; \
             gate FAILS when coach.rs is not wired into the dispatcher.\nFull response: {response}"
        )
    });

    // The FIRST trigger (long-query) must fire, not the zero-results trigger.
    assert!(
        hint.contains("200 characters") || hint.contains("shorter"),
        "T6: first-match hint must be the long-query hint, not zero-results; got: {hint:?}"
    );
    assert!(
        !hint.contains("No memories matched"),
        "T6: zero-results hint must NOT fire when long-query fires first; got: {hint:?}"
    );

    // Exactly one hint line in the text.
    let body = text(&response);
    let hint_line_count = body.matches("\nhint:").count();
    assert_eq!(
        hint_line_count, 1,
        "T6: exactly one \"hint:\" line must appear in content text (first-match-wins); \
         got {hint_line_count} in: {body:?}"
    );
}
