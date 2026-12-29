//! The public timestamp codec (PERSISTENCEKIT_SPEC I-3): the one place the
//! Rust port turns an epoch-millisecond instant into stored ISO-8601 text and
//! back. SQLite writes and reads TEXT timestamp columns through it, the
//! PostgreSQL array bind writes its timestamp elements through it, and the
//! kits above PersistenceKit format and parse their text dates through it:
//! LocusKit's manifest, recall and tunnel-ledger dates, GeniusLocusKit's
//! recall-window bounds, conversation date and grant date reads, and
//! GeniusLocusKit's preference-table `updated_at` stamps (whole-second form,
//! with `clamp_round_trip_ms` for the audit HLC millisecond).
//!
//! - [`format_iso8601`]: `YYYY-MM-DDTHH:MM:SS.fffZ`, clamped.
//! - [`format_iso8601_whole_seconds`]: `YYYY-MM-DDTHH:MM:SSZ`, clamped, the
//!   instant floored to its second. This is the codec's whole-second form; its
//!   Swift twin is `ISO8601.wholeSecondString(epochMilliseconds:)`, and the
//!   shared fixture `Tests/Conformance/timestamp_whole_seconds.tsv` pins both
//!   ports to the same bytes.
//! - [`format_iso8601_epoch_seconds`]: `YYYY-MM-DDTHH:MM:SS.fffZ`, clamped, from
//!   binary64 epoch seconds rounded half up to the millisecond, NaN as the
//!   epoch. Its Swift twin is `ISO8601.string(from:)` for a `Date` built with
//!   `Date(timeIntervalSince1970:)`, and the shared fixture
//!   `Tests/Conformance/timestamp_epoch_seconds.tsv` pins both ports to the
//!   same bytes.
//! - [`parse_iso8601`]: the one accept set (PERSISTENCEKIT_SPEC I-3) to epoch milliseconds.
//! - [`clamp_round_trip_ms`]: the write clamp the SQLite and PostgreSQL backends
//!   apply to an epoch-millisecond `TypedValue::Timestamp` before they store it;
//!   GeniusLocusKit's preference table also applies it once to the millisecond
//!   it shares between a stamp and the audit HLC.
//!   PostgreSQL binds the clamped value as a native TIMESTAMPTZ
//!   (`postgres::timestamp_param`). The InMemory backend stores the written
//!   value unclamped.
//!
//! The calendar is chrono's proleptic Gregorian: the writer for 0001-9999,
//! pinned by the shared fixture `Tests/Conformance/timestamp_text_edges.tsv`,
//! and the reader for 0000-9999 (year 0000 is pinned in
//! `parse_iso8601_reads_the_accepted_forms_as_swift_does`).
//!
//! ## Why clamp
//!
//! RFC 3339 text has four-digit years: [`parse_iso8601`] reads any of them,
//! 0000 included, but the writer keeps to 0001-9999, the range both ports
//! agree to store. An out-of-range epoch (a
//! nanosecond or seconds value stored where milliseconds were expected, a bad
//! Vault frontmatter date) would otherwise be written as `+58432-...` text
//! that never reads back, or, on PostgreSQL, stored as an instant no SQLite
//! estate could hold. Clamping is chosen over rejection because the write
//! must not fail for callers: the clamped value is wrong but readable, and the
//! warning is the signal to fix the upstream source.
//!
//! This root runs past 150 lines: it keeps its in-file tests, whose `include_str!` fixture
//! paths are relative to this file.

mod clamp_round_trip_ms;
mod format_iso8601;
mod format_iso8601_epoch_seconds;
mod format_iso8601_whole_seconds;
mod is_out_of_range_year_text;
mod max_round_trip_ms;
mod min_round_trip_ms;
mod parse_iso8601;
pub use clamp_round_trip_ms::clamp_round_trip_ms;
pub use format_iso8601::format_iso8601;
pub use format_iso8601_epoch_seconds::format_iso8601_epoch_seconds;
pub use format_iso8601_whole_seconds::format_iso8601_whole_seconds;
pub(crate) use is_out_of_range_year_text::is_out_of_range_year_text;
pub use max_round_trip_ms::MAX_ROUND_TRIP_MS;
pub use min_round_trip_ms::MIN_ROUND_TRIP_MS;
pub use parse_iso8601::parse_iso8601;

#[cfg(test)]
mod format_iso8601_epoch_seconds_tests;

#[cfg(test)]
mod tests {
    use super::*;

    /// The ledger form: floored to the second, euclidean before 1970, clamped
    /// at both bounds, and read back by `parse_iso8601`. The cases are the
    /// ones the ledger's own formatter was checked against.
    #[test]
    fn format_iso8601_whole_seconds_floors_and_clamps() {
        assert_eq!(format_iso8601_whole_seconds(0), "1970-01-01T00:00:00Z");
        assert_eq!(format_iso8601_whole_seconds(1_700_000_000_000), "2023-11-14T22:13:20Z");
        assert_eq!(format_iso8601_whole_seconds(1_700_000_000_999), "2023-11-14T22:13:20Z");
        assert_eq!(format_iso8601_whole_seconds(1_709_164_800_000), "2024-02-29T00:00:00Z");
        assert_eq!(format_iso8601_whole_seconds(-1), "1969-12-31T23:59:59Z");
        assert_eq!(format_iso8601_whole_seconds(-1_000), "1969-12-31T23:59:59Z");
        assert_eq!(format_iso8601_whole_seconds(i64::MAX), "9999-12-31T23:59:59Z");
        assert_eq!(format_iso8601_whole_seconds(i64::MIN), "0001-01-01T00:00:00Z");
        assert_eq!(parse_iso8601(&format_iso8601_whole_seconds(1_700_000_000_123)), Some(1_700_000_000_000));
    }

    /// Shared fixture `Tests/Conformance/timestamp_whole_seconds.tsv`: every row is an
    /// epoch-millisecond instant, the exact whole-second text both ports write for it
    /// (clamped, then floored to the second, euclidean before 1970), and a label that
    /// names the case in a failure message.
    #[test]
    fn timestamp_whole_seconds_fixture() {
        let fixture = include_str!("../../Tests/Conformance/timestamp_whole_seconds.tsv");
        let rows: Vec<Vec<&str>> = fixture
            .lines()
            .filter(|line| !line.is_empty() && !line.starts_with('#'))
            .map(|line| line.split('\t').collect())
            .collect();
        assert_eq!(rows.len(), 21);
        for row in rows {
            assert_eq!(
                format_iso8601_whole_seconds(row[0].parse::<i64>().unwrap()),
                row[1],
                "{}: {}",
                row[2],
                row[0]
            );
        }
    }

    /// Shared fixture `Tests/Conformance/timestamp_text_refusals.tsv`. Every text outside
    /// the one accept set (PERSISTENCEKIT_SPEC I-3) reads as no instant in both
    /// ports; a numeric offset `+hh:mm` still reads.
    #[test]
    fn parse_iso8601_refuses_the_shared_refusal_fixture() {
        let fixture = include_str!("../../Tests/Conformance/timestamp_text_refusals.tsv");
        let rows: Vec<Vec<&str>> = fixture
            .lines()
            .filter(|line| !line.is_empty() && !line.starts_with('#'))
            .map(|line| line.split('\t').collect())
            .collect();
        assert_eq!(rows.len(), 41);
        for row in rows {
            assert_eq!(parse_iso8601(row[0]), None, "{}: {}", row[1], row[0]);
        }
        assert_eq!(parse_iso8601("2026-10-05T19:22:00.500+02:00"), Some(1_791_220_920_500));
    }

    /// Accepted forms beside the canonical `...Z`: offsets are
    /// applied, a leap second before `Z` reads as the next minute's first
    /// instant, and a date before 1582-10-15 with an offset reads proleptic
    /// Gregorian.
    #[test]
    fn parse_iso8601_reads_the_accepted_forms_as_swift_does() {
        let cases: [(&str, i64); 12] = [
            ("2026-10-05T19:22:00.500+02:00", 1_791_220_920_500),
            ("2026-10-05T15:22:00.500-02:00", 1_791_220_920_500),
            ("2026-10-05T17:22:00.500-00:00", 1_791_220_920_500),
            ("2026-10-05T17:22:00.5+00:00", 1_791_220_920_500),
            ("2026-10-05T23:59:60Z", 1_791_244_800_000),
            ("1500-03-01T02:00:00+02:00", -14_826_672_000_000),
            ("1582-10-10T00:00:00+00:00", -12_219_724_800_000),
            ("0000-01-01T00:00:00+00:00", -62_167_219_200_000),
            ("0000-01-01T00:00:00Z", -62_167_219_200_000),
            ("2026-10-05T17:22:60Z", 1_791_220_980_000),
            ("2026-10-05T17:22:00.500123Z", 1_791_220_920_500),
            // Digits past the ninth are skipped; the fraction floors to .999
            ("2026-06-23T06:07:06.99999999999999999Z", 1_782_194_826_999),
        ];
        for (text, millis) in cases {
            assert_eq!(parse_iso8601(text), Some(millis), "{text}");
        }
    }

    #[test]
    fn clamp_round_trip_ms_bounds() {
        assert_eq!(clamp_round_trip_ms(i64::MIN), MIN_ROUND_TRIP_MS);
        assert_eq!(clamp_round_trip_ms(MIN_ROUND_TRIP_MS - 1), MIN_ROUND_TRIP_MS);
        assert_eq!(clamp_round_trip_ms(MIN_ROUND_TRIP_MS), MIN_ROUND_TRIP_MS);
        assert_eq!(clamp_round_trip_ms(0), 0);
        assert_eq!(clamp_round_trip_ms(MAX_ROUND_TRIP_MS), MAX_ROUND_TRIP_MS);
        assert_eq!(clamp_round_trip_ms(MAX_ROUND_TRIP_MS + 1), MAX_ROUND_TRIP_MS);
        assert_eq!(clamp_round_trip_ms(i64::MAX), MAX_ROUND_TRIP_MS);
    }
}
