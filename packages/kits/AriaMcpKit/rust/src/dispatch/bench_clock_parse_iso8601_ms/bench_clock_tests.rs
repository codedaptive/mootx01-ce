// codechi:test zit
// ─────────────────────────────────────────────────────────────────────────────
// Bench-clock unit tests
// ─────────────────────────────────────────────────────────────────────────────
//
// Three surfaces under test:
//
//   A. Parser — `bench_clock_parse_iso8601_ms` returns the correct epoch-ms
//      value for known instants and None for malformed / empty input.
//
//   B. Date helper — `bench_clock_days_from_ymd` matches known day-counts
//      for Unix epoch anchor dates.
//
//   C. Wall clock — `wall_now()` is positive and plausible (> year-2020 epoch).
//
// Note: `bench_clock_now()` uses process-global OnceLock + AtomicI64 statics.
// Those statics are initialised once per test binary and cannot be reset between
// tests. Direct unit testing of `bench_clock_now()` under controlled env values
// would require running each variant in a separate process (integration-test
// binary). The pure-function surfaces (A, B) give full coverage of the parser
// and counter arithmetic without that constraint; the process-level OnceLock
// behavior is exercised by `tests/orchestration_dispatch_clock_tests.rs`, which
// pins `MOOT_BENCH_EPOCH_NOW` in a fresh child process.
//
// A child of the parser's module so it reaches the private
// `bench_clock_days_from_ymd` without widening its visibility.

use super::{bench_clock_parse_iso8601_ms, bench_clock_days_from_ymd};
use crate::dispatch::wall_now;

// ── A. Parser ─────────────────────────────────────────────────────────────

/// 2026-07-25T00:00:00Z is the canonical replay seed epoch. Its epoch-ms
/// value is derived by:
///   TZ=UTC date -j -f "%Y-%m-%dT%H:%M:%SZ" "2026-07-25T00:00:00Z" +%s
///   => 1784937600 seconds == 1784937600000 ms
/// The Swift twin pins the same instant (`BenchClockTests.pinnedEnv`); the two must agree.
#[test]
fn parser_returns_correct_epoch_ms_for_canonical_instant() {
    // 2026-07-25T00:00:00Z: 1784937600 seconds since Unix epoch.
    let expected_ms: i64 = 1_784_937_600_000;
    let result = bench_clock_parse_iso8601_ms("2026-07-25T00:00:00Z");
    assert_eq!(
        result,
        Some(expected_ms),
        "canonical replay epoch must parse to {expected_ms}; got {result:?}"
    );
}

/// Unix epoch (1970-01-01T00:00:00Z) must parse to exactly 0 ms.
#[test]
fn parser_returns_zero_for_unix_epoch() {
    let result = bench_clock_parse_iso8601_ms("1970-01-01T00:00:00Z");
    assert_eq!(
        result,
        Some(0),
        "Unix epoch must parse to 0 ms; got {result:?}"
    );
}

/// Fractional-seconds form (3-digit ms) must parse correctly.
/// 1970-01-01T00:00:00.500Z == 500 ms.
#[test]
fn parser_handles_fractional_seconds() {
    let result = bench_clock_parse_iso8601_ms("1970-01-01T00:00:00.500Z");
    assert_eq!(
        result,
        Some(500),
        "fractional-seconds (.500Z) must parse to 500 ms; got {result:?}"
    );
}

/// +00:00 suffix (equivalent to Z) must parse correctly.
#[test]
fn parser_handles_plus_zero_offset() {
    let result_z      = bench_clock_parse_iso8601_ms("1970-01-01T00:00:00Z");
    let result_offset = bench_clock_parse_iso8601_ms("1970-01-01T00:00:00+00:00");
    assert_eq!(
        result_z, result_offset,
        "+00:00 and Z suffixes must parse to the same epoch-ms value"
    );
}

/// Empty string must return None — activates wall-clock mode.
#[test]
fn parser_returns_none_for_empty_string() {
    let result = bench_clock_parse_iso8601_ms("");
    assert!(result.is_none(), "empty string must return None; got {result:?}");
}

/// Malformed string must return None — wall-clock fallback, no panic.
#[test]
fn parser_returns_none_for_malformed_input() {
    for bad in &["not-a-date", "2026/07/25", "2026-07-25", "T00:00:00Z"] {
        let result = bench_clock_parse_iso8601_ms(bad);
        assert!(
            result.is_none(),
            "malformed input {bad:?} must return None; got {result:?}"
        );
    }
}

/// Two successive seconds are exactly 1000 ms apart when computed from
/// the parser: base_ms(T00:00:01Z) - base_ms(T00:00:00Z) == 1000.
/// This validates the step arithmetic the bench_clock_now counter relies on.
#[test]
fn consecutive_seconds_are_1000_ms_apart() {
    let t0 = bench_clock_parse_iso8601_ms("2026-07-25T00:00:00Z");
    let t1 = bench_clock_parse_iso8601_ms("2026-07-25T00:00:01Z");
    assert!(t0.is_some() && t1.is_some());
    assert_eq!(
        t1.unwrap() - t0.unwrap(),
        1000,
        "consecutive seconds must be exactly 1000 ms apart"
    );
}

// ── B. Date helper ────────────────────────────────────────────────────────

/// 1970-01-01 is day 0 in the Unix epoch.
#[test]
fn days_from_ymd_unix_epoch_is_zero() {
    let days = bench_clock_days_from_ymd(1970, 1, 1);
    assert_eq!(days, Some(0), "1970-01-01 must be day 0; got {days:?}");
}

/// Month 0 and month 13 must return None (out of range).
#[test]
fn days_from_ymd_rejects_invalid_month() {
    assert!(bench_clock_days_from_ymd(2026, 0, 1).is_none(), "month 0 must return None");
    assert!(bench_clock_days_from_ymd(2026, 13, 1).is_none(), "month 13 must return None");
}

/// Day 0 and day 32 must return None (out of range).
#[test]
fn days_from_ymd_rejects_invalid_day() {
    assert!(bench_clock_days_from_ymd(2026, 7, 0).is_none(), "day 0 must return None");
    assert!(bench_clock_days_from_ymd(2026, 7, 32).is_none(), "day 32 must return None");
}

// ── C. Wall clock ─────────────────────────────────────────────────────────

/// `wall_now()` must return a value clearly past 2020-01-01T00:00:00Z
/// (epoch-ms 1577836800000). A value below this threshold would indicate
/// a platform or unit-scale bug.
#[test]
fn wall_now_is_past_year_2020() {
    // 2020-01-01T00:00:00Z in epoch-ms.
    let year_2020_ms: i64 = 1_577_836_800_000;
    let now = wall_now();
    assert!(
        now > year_2020_ms,
        "wall_now() must return a time after 2020-01-01; got {now}"
    );
}
