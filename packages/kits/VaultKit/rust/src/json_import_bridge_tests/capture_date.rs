// codechi:test rit
//! Schema v1.2 capture_date: parse and the filed_at it sets.

use super::super::*;
use super::support::*;
use crate::json_import_bridge::parse_utc_iso8601_ms::parse_utc_iso8601_ms;
use locus_kit::filter::{Filter, HydrationLevel, Ordering, RecallFrame};

// MARK: Part 7 — schema v1.2: capture_date per-record import field
//
// Parser tests are pure (no estate). Pipeline tests use an in-memory estate
// and assert drawer.filed_at equals the per-record value.

#[test]
fn capture_date_parses_to_capture_date_ms() {
    // A valid UTC ISO8601 capture_date populates capture_date_ms on
    // JsonSeedRecord. Parser must accept it without "unknown key" rejection.
    let json = seed(
        r#"[{"id": "cd1", "content": "c", "event_time": "2026-01-01T00:00:00Z",
               "room": "rm", "capture_date": "2026-01-15T10:00:00Z"}]"#,
        "[]",
        "[]",
    );
    let file = JsonSeedFile::parse(json.as_bytes(), &JsonImportLimits::default(), 1_790_000_000_000)
        .expect("parse succeeds");
    let expected_ms =
        parse_utc_iso8601_ms("2026-01-15T10:00:00Z").expect("known-good UTC string");
    assert_eq!(
        file.records[0].capture_date_ms,
        Some(expected_ms),
        "capture_date_ms must equal the parsed UTC instant"
    );
}

#[test]
fn capture_date_absent_is_none() {
    // Records without capture_date must have capture_date_ms == None.
    let json = seed(ONE_RECORD, "[]", "[]");
    let file = JsonSeedFile::parse(json.as_bytes(), &JsonImportLimits::default(), 1_790_000_000_000)
        .expect("parse succeeds");
    assert_eq!(
        file.records[0].capture_date_ms, None,
        "capture_date_ms must be None when capture_date is absent"
    );
}

#[test]
fn malformed_capture_date_is_hard_error() {
    // A non-ISO8601 value must produce an adapterError naming the record.
    expect_parse_error(
        &seed(
            r#"[{"id": "cd-bad", "content": "c", "event_time": "2026-01-01T00:00:00Z",
                   "room": "rm", "capture_date": "not-a-date"}]"#,
            "[]",
            "[]",
        ),
        &JsonImportLimits::default(),
        &["capture_date", "cd-bad"],
    );
}

#[test]
fn offset_capture_date_is_rejected() {
    // Offset forms are not UTC ISO8601 — must be rejected for cross-port parity.
    expect_parse_error(
        &seed(
            r#"[{"id": "cd-offset", "content": "c", "event_time": "2026-01-01T00:00:00Z",
                   "room": "rm", "capture_date": "2026-01-15T10:00:00+05:30"}]"#,
            "[]",
            "[]",
        ),
        &JsonImportLimits::default(),
        &["capture_date"],
    );
}

#[test]
fn golden_pin_capture_date_filed_at() {
    let (coordinator, handle) = open_estate();

    const NOW_FAR_FUTURE: i64 = 2_000_000_000_000i64; // ~2033-05-18

    let json = seed(
        r#"[{"id": "gp1", "content": "Golden pin record.",
               "event_time": "2026-01-15T10:00:00Z", "room": "rm",
               "capture_date": "2026-01-15T10:00:00Z"}]"#,
        "[]",
        "[]",
    );
    let path_guard = temp_seed_file(&json);
    let path = path_guard.path();
    let _ = {
        let mut bridge = JsonImportBridge::new(std::sync::Arc::clone(&coordinator));
        bridge
            .import_seed(
                path,
                &handle,
                None,
                NOW_FAR_FUTURE,
                None,
                genius_locus_kit::EncodeSpeed::Foreground,
            )
            .expect("import succeeds")
    };

    let frame = RecallFrame {
        filter_chain: vec![Filter::Unconfirmed],
        hydration_level: HydrationLevel::Full,
        limit: Some(10),
        ordering: Ordering::ByEventTimeDesc,
        as_of: None,
        trace_limit: None,
    };
    let drawers = coordinator
        .lock()
        .unwrap()
        .recall(&handle, frame, NOW_FAR_FUTURE)
        .expect("recall");
    let gp1 = drawers
        .iter()
        .find(|d| d.content == "Golden pin record.")
        .expect("gp1 present");

    // Golden pin: 2026-01-15T10:00:00Z in epoch milliseconds.
    // Derivation: 2026-01-01 = 1767225600 s; +14 days = 1768435200 s;
    // +10 h = 1768471200 s = 1768471200000 ms.
    // Cross-port contract: both ports assert the same value.
    const EXPECTED_MS: i64 = 1_768_471_200_000i64;
    assert_eq!(
        gp1.filed_at, EXPECTED_MS,
        "golden-pin: filed_at must be 2026-01-15T10:00:00Z (1768471200000 ms); got {}",
        gp1.filed_at
    );
}
