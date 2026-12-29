// TunnelReviewLedger+ISOTimestamp.swift
//
// The ledger's canonical whole-second UTC ISO-8601 timestamps, formatted by
// the shared civil-calendar algorithm so both ports emit identical bytes.

import Foundation

extension TunnelReviewLedger {

    // MARK: Canonical ISO-8601 (shared civil-calendar algorithm)

    /// Format a Date as canonical whole-second UTC ISO-8601.
    ///
    /// Truncates (floors) to whole seconds, then runs Howard Hinnant's
    /// civil-from-days algorithm (proleptic Gregorian) rather than
    /// `ISO8601DateFormatter`, so the bytes match the Rust port's
    /// `persistence_kit::timestamp::format_iso8601_whole_seconds` and do not depend
    /// on the formatter. `TunnelReviewLedgerTests.goldenFixtureBytes` pins the two.
    ///
    /// The floored second is clamped to 0001-01-01T00:00:00Z ..
    /// 9999-12-31T23:59:59Z, the range the Rust codec clamps to, so the two
    /// ports write the same bytes for every instant; a NaN date writes the
    /// epoch, as PersistenceKit's `ISO8601` does. The comparisons run on the
    /// Double before narrowing, so no input traps.
    public static func isoTimestamp(_ date: Date) -> String {
        let floored = date.timeIntervalSince1970.rounded(.down)
        let secs: Int64
        if floored.isNaN {
            secs = 0
        } else if floored <= Double(minEpochSeconds) {
            secs = minEpochSeconds
        } else if floored >= Double(maxEpochSeconds) {
            secs = maxEpochSeconds
        } else {
            secs = Int64(floored)
        }
        return isoTimestamp(epochSeconds: secs)
    }

    /// 0001-01-01T00:00:00Z and 9999-12-31T23:59:59Z in epoch seconds: the
    /// PersistenceKit write bounds (`MIN_ROUND_TRIP_MS` / `MAX_ROUND_TRIP_MS`
    /// floored to the second).
    static let minEpochSeconds: Int64 = -62_135_596_800
    static let maxEpochSeconds: Int64 = 253_402_300_799

    /// Same, from raw epoch seconds, clamped to the same bounds. Algorithm:
    /// Howard Hinnant's `civil_from_days` (public domain), the standard
    /// days→(y,m,d) conversion; euclidean division keeps pre-1970 instants
    /// correct.
    public static func isoTimestamp(epochSeconds rawSecs: Int64) -> String {
        let secs = min(max(rawSecs, minEpochSeconds), maxEpochSeconds)
        let days = floorDiv(secs, 86_400)
        let sod = secs - days * 86_400 // seconds-of-day, always 0..<86400
        // civil_from_days
        let z = days + 719_468
        let era = floorDiv(z, 146_097)
        let doe = z - era * 146_097                                   // day-of-era 0..<146097
        let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365
        let doy = doe - (365 * yoe + yoe / 4 - yoe / 100)             // day-of-year (Mar-based)
        let mp = (5 * doy + 2) / 153                                  // month index 0=Mar
        let d = doy - (153 * mp + 2) / 5 + 1
        let m = mp < 10 ? mp + 3 : mp - 9
        let y = yoe + era * 400 + (m <= 2 ? 1 : 0)
        return String(
            format: "%04d-%02d-%02dT%02d:%02d:%02dZ",
            y, m, d, sod / 3600, (sod % 3600) / 60, sod % 60)
    }

    private static func floorDiv(_ a: Int64, _ b: Int64) -> Int64 {
        let q = a / b
        return (a % b != 0 && (a < 0) != (b < 0)) ? q - 1 : q
    }
}
