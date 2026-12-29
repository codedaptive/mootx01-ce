// ISO8601+Formatting.swift
//
// The canonical timestamp text forms the writer prints, in the proleptic
// Gregorian calendar.

import Foundation
import OSLog

extension ISO8601 {
    /// Format epoch milliseconds as `YYYY-MM-DDTHH:MM:SSZ` in UTC, with a
    /// four-digit year in the proleptic Gregorian calendar.
    ///
    /// Clamps to [`minRoundTripMilliseconds`, `maxRoundTripMilliseconds`],
    /// logging a warning when changed, then floors to the whole second
    /// (euclidean: -1 ms prints `1969-12-31T23:59:59Z`). This is the twin of
    /// Rust's `timestamp::format_iso8601_whole_seconds`. `date(from:)` reads
    /// the text back to the clamped, floored instant.
    public static func wholeSecondString(epochMilliseconds millis: Int64) -> String {
        canonicalText(millis: clampRoundTripMilliseconds(millis), includeMilliseconds: false)
    }

    /// Format a `Date` as an RFC-3339 string for storage in a TEXT timestamp
    /// column: `YYYY-MM-DDTHH:MM:SS.fffZ`, UTC, always three fraction digits.
    /// The millisecond and the clamp are `epochMilliseconds(from:)`.
    ///
    /// ## Calendar: proleptic Gregorian
    ///
    /// The date is printed in the proleptic Gregorian calendar for every year
    /// 0001-9999, the calendar `date(from:)` assumes. It is built
    /// by hand from integer milliseconds (Hinnant's `civil_from_days`) rather
    /// than with `ISO8601DateFormatter`, whose hybrid calendar prints Julian
    /// dates before 1582-10-15 that the readers then misread by days. The
    /// shared fixture `Tests/Conformance/timestamp_text_edges.tsv` pins the
    /// text in both ports.
    public static func string(from date: Date) -> String {
        canonicalText(millis: epochMilliseconds(from: date))
    }

    /// Clamp integer milliseconds to the same write range as the Rust codec.
    private static func clampRoundTripMilliseconds(_ millis: Int64) -> Int64 {
        if millis < minRoundTripMilliseconds {
            iso8601Log.warning(
                "ISO8601: timestamp \(millis, privacy: .public) ms is below the RFC-3339 minimum year (0001); clamping to \(minRoundTripMilliseconds, privacy: .public) to preserve round-trip. Investigate the upstream source of this value."
            )
            return minRoundTripMilliseconds
        } else if millis > maxRoundTripMilliseconds {
            iso8601Log.warning(
                "ISO8601: timestamp \(millis, privacy: .public) ms exceeds the RFC-3339 maximum year (9999); clamping to \(maxRoundTripMilliseconds, privacy: .public) to preserve round-trip. Investigate the upstream source of this value."
            )
            return maxRoundTripMilliseconds
        }
        return millis
    }

    /// Print epoch milliseconds (already within the clamp bounds) as
    /// `YYYY-MM-DDTHH:MM:SS.fffZ` in the proleptic Gregorian calendar, or
    /// `YYYY-MM-DDTHH:MM:SSZ` with the fraction floored away. `date(from:)`
    /// reads both forms.
    private static func canonicalText(millis: Int64, includeMilliseconds: Bool = true) -> String {
        // Floor division, so instants before 1970 land on the right day and a
        // non-negative millisecond of the day.
        let msPerDay: Int64 = 86_400_000
        var days = millis / msPerDay
        var msOfDay = millis % msPerDay
        if msOfDay < 0 {
            msOfDay += msPerDay
            days -= 1
        }

        // Howard Hinnant's civil_from_days: proleptic Gregorian, the inverse
        // of the days_from_civil in `date(from:)`.
        let z = days + 719_468
        let era = (z >= 0 ? z : z - 146_096) / 146_097
        let doe = z - era * 146_097                                    // [0, 146096]
        let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365 // [0, 399]
        let doy = doe - (365 * yoe + yoe / 4 - yoe / 100)              // [0, 365]
        let mp = (5 * doy + 2) / 153                                   // [0, 11], March-based
        let day = doy - (153 * mp + 2) / 5 + 1                         // [1, 31]
        let month = mp < 10 ? mp + 3 : mp - 9                          // [1, 12]
        let year = yoe + era * 400 + (month <= 2 ? 1 : 0)

        let hour = msOfDay / 3_600_000
        let minute = msOfDay / 60_000 % 60
        let second = msOfDay / 1000 % 60
        let fraction = msOfDay % 1000

        // Fixed-width ASCII in one buffer: 24 bytes with milliseconds, 20
        // without. The year is always 0001-9999 after the clamp.
        var out = [UInt8](repeating: 0, count: includeMilliseconds ? 24 : 20)
        func put(_ value: Int64, at index: Int, width: Int) {
            var v = value
            for i in stride(from: index + width - 1, through: index, by: -1) {
                out[i] = UInt8(48 + v % 10)
                v /= 10
            }
        }
        put(year, at: 0, width: 4)
        out[4] = 45 // -
        put(month, at: 5, width: 2)
        out[7] = 45 // -
        put(day, at: 8, width: 2)
        out[10] = 84 // T
        put(hour, at: 11, width: 2)
        out[13] = 58 // :
        put(minute, at: 14, width: 2)
        out[16] = 58 // :
        put(second, at: 17, width: 2)
        if includeMilliseconds {
            out[19] = 46 // .
            put(fraction, at: 20, width: 3)
        }
        out[out.count - 1] = 90 // Z
        return String(decoding: out, as: UTF8.self)
    }
}
