// ISO8601+Parsing.swift
//
// The reader of stored timestamp text: the one accept set both ports read.

import Foundation

extension ISO8601 {
    /// Parse stored timestamp text: the one accept set both ports read
    /// (PERSISTENCEKIT_SPEC I-3). Returns `nil` for every other text, which
    /// the readers treat as a corrupt stored value.
    ///
    /// ## The accept set
    ///
    /// `YYYY-MM-DDTHH:MM:SS`, every field fixed-width ASCII digits and an
    /// uppercase `T`; optionally `.` and one or more digits; then an
    /// uppercase `Z`, or `+hh:mm` / `-hh:mm`, which is applied. The day must
    /// exist in the proleptic Gregorian calendar, hour 00-23, minute 00-59,
    /// second 00-59, offset hour 00-23 and offset minute 00-59. Second 60 is
    /// read only before `Z`, as the next minute's first instant; with an
    /// offset it is refused.
    /// Nothing may follow the zone. Pinned by the shared fixture
    /// `Tests/Conformance/timestamp_text_refusals.tsv` and by
    /// `TimestampTextEdgesTests.acceptedFormsReadTheRustInstant`.
    ///
    /// ## Why a hand parser, not `ISO8601DateFormatter`
    ///
    /// The formatter accepts text the Rust port refuses (text after `Z`,
    /// `+0200`, `+02`, `+24:00`), so the two ports read the same stored text
    /// differently. Its hybrid calendar reads dates before 1582-10-15 as
    /// Julian, which is not the proleptic Gregorian calendar the writer
    /// prints, and it accepts Julian-only days such as `1500-02-29`. It is
    /// also ICU-backed and costs microseconds per call even cached: the
    /// Merkle rollup re-decodes every drawer in a room on each insert, so
    /// this parse runs O(N²) times during a large import, and a stack sample
    /// showed the formatter at ≈80% of total CPU. This parser allocates one
    /// byte array and touches no ICU.
    ///
    /// Fractional seconds are read as integer nanoseconds (digits past the
    /// ninth are skipped) and floored to the millisecond, so both ports read the same
    /// millisecond for every accepted text. Only externally authored text
    /// carries more than three fraction digits (both writers print exactly
    /// three); for it, `.4996` reads as `.499`, and `.9995` or any longer run
    /// of nines stays inside its own second as `.999`. Written back through
    /// `epochMilliseconds(from:)`, the instant stores that same millisecond.
    public static func date(from string: String) -> Date? {
        let u = Array(string.utf8)
        // Shortest accepted form "YYYY-MM-DDTHH:MM:SSZ" is 20 bytes.
        guard u.count >= 20 else { return nil }

        // ASCII digit at index i → its value, else nil.
        func digit(_ i: Int) -> Int? {
            let c = u[i]
            return (c >= 48 && c <= 57) ? Int(c - 48) : nil
        }
        // Fixed-width unsigned integer from `len` digits starting at `start`.
        func uint(_ start: Int, _ len: Int) -> Int? {
            var v = 0
            for i in start..<(start + len) {
                guard let d = digit(i) else { return nil }
                v = v * 10 + d
            }
            return v
        }

        // Structural separators: '-' '-' 'T' ':' ':' (uppercase T only).
        guard u[4] == 45, u[7] == 45, u[10] == 84, u[13] == 58, u[16] == 58 else { return nil }
        guard let year = uint(0, 4), let month = uint(5, 2), let day = uint(8, 2),
              let hour = uint(11, 2), let minute = uint(14, 2), let second = uint(17, 2)
        else { return nil }

        // Range and calendar checks. Second 60 is admitted here and refused
        // below unless the zone is `Z`.
        guard month >= 1, month <= 12, hour <= 23, minute <= 59, second <= 60 else { return nil }
        guard day >= 1, day <= daysInMonth(month, year: year) else { return nil }

        // Optional fractional seconds: '.' followed by ≥1 digit. The first
        // nine digits are read as integer nanoseconds and any further digits
        // are skipped, as chrono does. Summing an unbounded digit run in a
        // Double would round a long run of nines up to a whole second.
        var idx = 19
        var nanoseconds = 0
        if idx < u.count, u[idx] == 46 {
            idx += 1
            var place = 100_000_000
            var sawDigit = false
            while idx < u.count, let d = digit(idx) {
                nanoseconds += d * place
                place /= 10
                idx += 1
                sawDigit = true
            }
            guard sawDigit else { return nil }
        }

        // The zone: 'Z' as the last byte, or exactly six bytes `±hh:mm`
        // ('+' 43, '-' 45, ':' 58) as the last six. Anything else, including
        // text after the zone, a U+2212 minus sign (not ASCII), `+hhmm` and
        // `+hh`, fails here.
        var offsetSeconds = 0
        if idx == u.count - 1, u[idx] == 90 {
            offsetSeconds = 0
        } else if idx + 6 == u.count, u[idx] == 43 || u[idx] == 45, u[idx + 3] == 58,
                  let offsetHour = uint(idx + 1, 2), let offsetMinute = uint(idx + 4, 2),
                  offsetHour <= 23, offsetMinute <= 59, second <= 59 {
            let magnitude = offsetHour * 3600 + offsetMinute * 60
            offsetSeconds = u[idx] == 43 ? magnitude : -magnitude
        } else {
            return nil
        }

        // Days since 1970-01-01 (Howard Hinnant's days_from_civil — proleptic
        // Gregorian, matches Unix-epoch day counting and chrono).
        let y = month <= 2 ? year - 1 : year
        let era = (y >= 0 ? y : y - 399) / 400
        let yoe = y - era * 400
        let doy = (153 * (month + (month > 2 ? -3 : 9)) + 2) / 5 + day - 1
        let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy
        let days = era * 146097 + doe - 719468

        // Local wall time minus the offset is UTC: `+02:00` is two hours
        // ahead of UTC, so its instant is two hours earlier.
        // Fraction digits past the millisecond are floored (PERSISTENCEKIT_SPEC I-3),
        // so both ports read the same
        // millisecond: `.4996` reads as `.499`, and `.9995` (or any run of
        // nines) stays inside its own second as `.999`. The `Date` is built by
        // `date(epochMilliseconds:)`, the one construction every reader of a
        // stored millisecond shares, so text and PostgreSQL's integer
        // microseconds read back the same `Date`.
        let unixSeconds = Int64(days * 86400 + hour * 3600 + minute * 60 + second - offsetSeconds)
        let milliseconds = Int64(nanoseconds / 1_000_000)
        return date(epochMilliseconds: unixSeconds * 1000 + milliseconds)
    }

    static func daysInMonth(_ month: Int, year: Int) -> Int {
        switch month {
        case 1, 3, 5, 7, 8, 10, 12: return 31
        case 4, 6, 9, 11: return 30
        case 2:
            let leap = (year % 4 == 0 && year % 100 != 0) || (year % 400 == 0)
            return leap ? 29 : 28
        default: return 0
        }
    }
}
