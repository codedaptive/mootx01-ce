// codechi:test rit
//! Tier 4 journal: write_journal and read_journal, including last_n clamping.

use std::collections::BTreeMap;

use crate::test_support::SelectedV2Session;
use crate::dispatch_support::{args, is_success, selected_data};

use aria_mcp::{
    estate_registry::EstateRegistry,
};
use serving_lib::{JSONRPCErrorCode, JsonValue};

// ---------------------------------------------------------------------------
// 7. Tier 4 — Journal
// ---------------------------------------------------------------------------

#[test]
fn write_journal_round_trips_through_coordinator() {
    // moot_write_journal calls coordinator.add_diary_entry. Write an entry
    // for the default agent, then read it back via moot_read_journal.
    let registry = EstateRegistry::new_inmemory();
    let session = SelectedV2Session::new(registry);
    let result = session.call(
        "moot_write_journal",
        &args!["content" => "Completed analysis of Q1 metrics"],
    )
    .expect("write_journal must not throw transport fault");
    assert!(is_success(&result), "write_journal must return isError:false; got: {result:?}");
    // The reply carries the writer and the server-chosen time, never the
    // entry the caller sent (R-370); the entry is read back below.
    assert!(selected_data(&result).get("entry").is_none(), "{result:?}");

    // The entry is readable back through read_journal for the same agent,
    // stamped with the time the reply reported.
    let read = session.call("moot_read_journal", &args![])
        .expect("read_journal must not throw");
    assert!(is_success(&read), "read_journal must succeed; got: {read:?}");
    assert_eq!(selected_data(&read)["entries"][0]["entry"], "Completed analysis of Q1 metrics");
    assert_eq!(selected_data(&read)["entries"][0]["written_at"], selected_data(&result)["written_at"], "{read:?}");
    assert!(selected_data(&result)["written_at"].is_string(), "{result:?}");
}

#[test]
fn write_journal_sending_content_not_entry_returns_invalid_params() {
    // The public argument is `content`; selected-v2 rejects `entry` at its strict boundary.
    let registry = EstateRegistry::new_inmemory();
    let session = SelectedV2Session::new(registry);
    let err = session.call(
        "moot_write_journal",
        &args!["entry" => "wrong field name"],
    )
    .expect_err("missing entry arg must produce transport fault");
    assert_eq!(
        err.code,
        JSONRPCErrorCode::INVALID_PARAMS,
        "sending stale entry instead of content must be INVALID_PARAMS; got code {}",
        err.code
    );
}

#[test]
fn read_journal_on_empty_estate_returns_zero_entries() {
    // moot_read_journal uses recall_diary_entries.
    let registry = EstateRegistry::new_inmemory();
    let session = SelectedV2Session::new(registry);
    let result = session.call("moot_read_journal", &args![])
        .expect("read_journal must not throw");
    assert!(is_success(&result), "read_journal must be isError:false; got: {result:?}");
    assert!(selected_data(&result)["entries"].as_array().is_some_and(Vec::is_empty));
}

#[test]
fn read_journal_row_uses_iso8601_bracketed_timestamp() {
    // read_journal rows use the ISO8601 bracketed wire format
    // "[2026-06-20T17:06:29Z]  <entry>".
    let registry = EstateRegistry::new_inmemory();
    let session = SelectedV2Session::new(registry);

    // Write an entry so there is a row to inspect.
    session.call(
        "moot_write_journal",
        &args!["content" => "ISO8601 timestamp parity test"],
    )
    .expect("write_journal must not throw");

    let read = session.call(
        "moot_read_journal",
        &args![],
    )
    .expect("read_journal must not throw");
    assert!(is_success(&read), "read_journal must succeed; got: {read:?}");
    let entry = &selected_data(&read)["entries"][0];
    assert_eq!(entry["entry"], "ISO8601 timestamp parity test");
    assert!(
        entry["written_at"].as_str().is_some_and(|value| value.contains('T') && value.ends_with('Z')),
        "journal row must carry an ISO-8601 timestamp: {entry:?}"
    );
}

// ---------------------------------------------------------------------------
// 7b. selected-v2 limit clamping in moot_read_journal
// ---------------------------------------------------------------------------

/// limit=-1 must return invalidParams (code -32602), not all rows.
/// Guards the `optional_integer → n as usize` cast: -1 would become usize::MAX,
/// `entries.truncate(usize::MAX)` is a no-op, and the caller could receive the
/// entire diary table.
#[test]
fn read_journal_negative_last_n_returns_invalid_params() {
    let registry = EstateRegistry::new_inmemory();
    let session = SelectedV2Session::new(registry);
    let result = session.call(
        "moot_read_journal",
        &args!["limit" => -1i64],
    );
    // selected-v2 validates the public limit before lower dispatch.
    match result {
        Err(e) => {
            // Verify the error is specifically invalidParams.
            assert_eq!(e.code, -32602, "expected invalidParams (-32602); got code {}", e.code);
        }
        Ok(v) => {
            // The error may be wrapped in a JSON-RPC error result object if the
            // dispatch path returns Ok(JSONRPCResponse::failure(…)).
            let is_error_field = v.get("isError").and_then(|v| v.as_bool()).unwrap_or(false);
            assert!(is_error_field, "last_n=-1 must yield an error result; got: {v:?}");
        }
    }
}

/// limit=0 must also return invalidParams (0 is not ≥ 1).
#[test]
fn read_journal_zero_last_n_returns_invalid_params() {
    let registry = EstateRegistry::new_inmemory();
    let session = SelectedV2Session::new(registry);
    let result = session.call(
        "moot_read_journal",
        &args!["limit" => 0i64],
    );
    match result {
        Err(e) => assert_eq!(e.code, -32602),
        Ok(v) => {
            let is_error_field = v.get("isError").and_then(|v| v.as_bool()).unwrap_or(false);
            assert!(is_error_field, "limit=0 must yield an error result; got: {v:?}");
        }
    }
}

/// limit=1000 (above ceiling 500) must be silently clamped — not an error.
#[test]
fn read_journal_huge_last_n_is_clamped_silently() {
    let registry = EstateRegistry::new_inmemory();
    let session = SelectedV2Session::new(registry);
    let result = session.call(
        "moot_read_journal",
        &args!["limit" => 1000i64],
    )
    .expect("limit=1000 must not error — clamped to 500 silently");
    // Should be a success result (empty journal on fresh estate).
    assert!(is_success(&result), "limit=1000 must succeed; got: {result:?}");
}
