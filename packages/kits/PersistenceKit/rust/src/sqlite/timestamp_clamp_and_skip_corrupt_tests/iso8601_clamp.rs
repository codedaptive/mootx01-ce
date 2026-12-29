// codechi:test zit
//! Unit tests: the ISO-8601 write-boundary clamp and the shared timestamp text fixture.

use super::*;

// ─────────────────────────────────────────────────────────────────
// 1. Write-boundary clamp: format_iso8601 must NOT produce unparseable strings
// ─────────────────────────────────────────────────────────────────

/// A timestamp value beyond year 9999 (the ms-era poison analog: a
/// nanosecond epoch accidentally stored where milliseconds were expected).
/// When stored via `TypedValue::Timestamp`, the write seam must clamp it to
/// the RFC-3339 maximum (year 9999) rather than writing a "+NNNNN-..."
/// string that `parse_iso8601` cannot read back.
#[test]
fn iso8601_clamps_future_poison_and_round_trips() {
    // A nanosecond-epoch value accidentally stored as milliseconds:
    // 1_700_000_000_000_000_000 ns ≈ year 55-million as ms.
    let poison_ms: i64 = 1_700_000_000_000_000_000;
    assert!(
        poison_ms > MAX_ROUND_TRIP_MS,
        "precondition: poison value must exceed the max round-trip boundary"
    );

    let formatted = format_iso8601(poison_ms);

    // The clamped value must be parseable by parse_iso8601.
    let parsed = parse_iso8601(&formatted).expect(
        "format_iso8601 output must always be parseable by parse_iso8601 — the clamp invariant"
    );
    assert!(
        parsed <= MAX_ROUND_TRIP_MS,
        "clamped value must not exceed the max round-trip boundary"
    );
    // Must not contain a 5-digit year prefix like "+55000000-".
    assert!(
        !formatted.starts_with('+'),
        "clamped timestamp must use a 4-digit year, not a +NNNNN prefix"
    );
}

/// Same guard for below-minimum values (before year 0001).
#[test]
fn iso8601_clamps_ancient_poison_and_round_trips() {
    let poison_ms: i64 = -100_000_000_000_000_i64; // Far before year 0001
    assert!(
        poison_ms < MIN_ROUND_TRIP_MS,
        "precondition: value must be below the min round-trip boundary"
    );

    let formatted = format_iso8601(poison_ms);
    let parsed = parse_iso8601(&formatted).expect(
        "format_iso8601 output must always be parseable — ancient value clamp invariant"
    );
    assert!(
        parsed >= MIN_ROUND_TRIP_MS,
        "clamped value must not be below the min round-trip boundary"
    );
}

/// Values inside the valid range must round-trip unchanged.
#[test]
fn iso8601_passes_through_in_range_value() {
    let normal: i64 = 1_700_000_000_000; // ~2023-11-14, epoch milliseconds
    let formatted = format_iso8601(normal);
    let parsed = parse_iso8601(&formatted)
        .expect("in-range iso8601 must always round-trip");
    assert_eq!(parsed, normal, "in-range timestamp must round-trip without change");
}

/// The ceiling is the last millisecond of year 9999: clamping keeps the
/// fraction.
#[test]
fn iso8601_year_9999_clamp_keeps_the_fraction() {
    assert_eq!(format_iso8601(MAX_ROUND_TRIP_MS), "9999-12-31T23:59:59.999Z");
    assert_eq!(format_iso8601(MAX_ROUND_TRIP_MS + 1), "9999-12-31T23:59:59.999Z");
    assert_eq!(format_iso8601(i64::MAX), "9999-12-31T23:59:59.999Z");
    assert_eq!(format_iso8601(MIN_ROUND_TRIP_MS - 1), "0001-01-01T00:00:00.000Z");
    assert_eq!(format_iso8601(i64::MIN), "0001-01-01T00:00:00.000Z");
}

/// Shared conformance fixture `Tests/Conformance/timestamp_text_edges.tsv`. Each instant writes
/// exactly the fixture text, proleptic Gregorian before 1582-10-15 as
/// after it, and reads back to its millisecond. A reader-only row
/// (fourth column `read`) is external text: it is only read, to its
/// millisecond with the fraction floored.
#[test]
fn iso8601_timestamp_text_edges_fixture() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../Tests/Conformance/timestamp_text_edges.tsv");
    let fixture = std::fs::read_to_string(path).expect("shared fixture");
    let mut rows = 0;
    for line in fixture.lines().filter(|l| !l.trim().is_empty() && !l.starts_with('#')) {
        let f: Vec<&str> = line.split('\t').collect();
        let (millis, text, label) = (f[0].parse::<i64>().expect("millis"), f[1], f[2]);
        let read_only = f.get(3) == Some(&"read");
        if !read_only {
            assert_eq!(format_iso8601(millis), text, "{label}");
        }
        assert_eq!(parse_iso8601(text), Some(millis), "{label}");
        rows += 1;
    }
    assert_eq!(rows, 22);
}
