// codechi:test rit
//! The HLC on a capture's audit event: physical time in milliseconds, monotonic within one `now`.
use super::*;

// -----------------------------------------------------------------
// HLC unit contract — physical_time must be milliseconds
//
// The store's `now` clock is epoch milliseconds, and send() receives it with
// no conversion. These tests verify the contract so a future regression is
// caught at CI rather than at federation time.
//
// Implementation note: we read the HLC back from the audit log via
// `store.storage().audit_log().events_for_row(uuid)` — the same
// pattern the other audit-log tests under `tests/` use.
// -----------------------------------------------------------------

/// After add_drawer with a known `now` in epoch milliseconds, the HLC
/// physical_time in the genesis audit event must equal that millisecond
/// value, and physical_seconds_since_epoch() must round-trip back to the
/// original seconds value.
#[test]
fn hlc_physical_time_is_milliseconds_after_capture() {
    // A concrete epoch-milliseconds value (2025-12-06 ~00:00 UTC).
    const CAPTURE_MILLIS: i64 = 1_765_000_000_000;
    const CAPTURE_SECS: i64 = CAPTURE_MILLIS / 1000;

    let store = open_store_at(CAPTURE_MILLIS);
    let d = sample_drawer("hlc-ms-d1", "wing", "room", "content");
    store.add_drawer(&d, CAPTURE_MILLIS).unwrap();

    let row_uuid = Uuid::parse_str(&tid("hlc-ms-d1")).unwrap();
    let events = store
        .storage()
        .audit_log()
        .events_for_row(row_uuid)
        .unwrap();
    assert!(!events.is_empty(), "capture must emit a genesis audit event");

    let hlc = events[0].hlc;
    // physical_time MUST be milliseconds.
    assert_eq!(
        hlc.physical_time,
        CAPTURE_MILLIS,
        "HLC physical_time must be epoch milliseconds (now * 1000 = {}), \
         got {} — a value near zero indicates the unit bug (seconds fed \
         instead of milliseconds)",
        CAPTURE_MILLIS,
        hlc.physical_time
    );

    // physical_seconds_since_epoch() divides by 1000; must return
    // the original seconds value — not 1970.
    assert_eq!(
        hlc.physical_seconds_since_epoch(),
        CAPTURE_SECS,
        "physical_seconds_since_epoch() must return original epoch seconds {}, \
         got {} (near zero = 1970-era indicates unit mismatch)",
        CAPTURE_SECS,
        hlc.physical_seconds_since_epoch()
    );
}

/// Two add_drawer calls at the same `now` must produce monotonically
/// increasing HLCs (logical counter bumps when physical doesn't advance).
/// This validates the HLC generator works correctly with millis as input.
#[test]
fn hlc_monotonic_within_same_second() {
    // Epoch MILLISECONDS — the `now` the store and HLC take.
    const CAPTURE_MILLIS: i64 = 1_765_000_000_000;

    let store = open_store_at(CAPTURE_MILLIS);
    let d1 = sample_drawer("hlc-mono-d1", "wing", "room", "alpha");
    let d2 = sample_drawer("hlc-mono-d2", "wing", "room", "beta");
    store.add_drawer(&d1, CAPTURE_MILLIS).unwrap();
    store.add_drawer(&d2, CAPTURE_MILLIS).unwrap();

    let row1 = Uuid::parse_str(&tid("hlc-mono-d1")).unwrap();
    let row2 = Uuid::parse_str(&tid("hlc-mono-d2")).unwrap();
    let hlc1 = store.storage().audit_log().events_for_row(row1).unwrap()[0].hlc;
    let hlc2 = store.storage().audit_log().events_for_row(row2).unwrap()[0].hlc;

    assert!(
        hlc1 < hlc2,
        "HLCs must be strictly increasing: {:?} should be < {:?}",
        hlc1, hlc2
    );
    // Both share the same physical ms since wall clock didn't advance.
    assert_eq!(hlc1.physical_time, CAPTURE_MILLIS);
    assert_eq!(hlc2.physical_time, CAPTURE_MILLIS);
    // Logical counter must have bumped.
    assert_eq!(hlc2.logical_count, hlc1.logical_count + 1);
}
