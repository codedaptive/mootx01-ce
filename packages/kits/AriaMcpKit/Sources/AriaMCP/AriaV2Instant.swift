import Foundation

/// The ARIA caller-instant accept set (ARIA_MCP_INTERFACE §16.1),
/// the one parser every caller-supplied instant on the v2 surface goes
/// through: file-memory `event_time`, the `start_date` / `end_date` bounds,
/// the lens window and split arguments, dream `now`, and (fractions refused)
/// the journal and fact dates.
///
/// Accepted, and nothing else:
/// - `YYYY-MM-DDTHH:MM:SS`, every field fixed-width ASCII digits (year 4, the
///   rest 2), a day the month has, hour 00-23, minute and second 00-59;
/// - with `fraction`, a `.` and one or more digits (the first three are kept
///   as milliseconds, the rest dropped);
/// - then `Z`, or an offset `+hh:mm`, `+hhmm` or `+hh` (or `-`), offset hour
///   00-23 and minute 00-59, which is applied.
///
/// Why not `ISO8601DateFormatter`: Foundation also accepts single-digit
/// fields, other year widths, `z`, `GMT`, text after the zone, hour 24,
/// out-of-range offsets, and a day the month does not have (rolled into the
/// next month), so it files or filters on an instant the caller did not
/// write. This parser is plain arithmetic, so both ports accept the same
/// spellings and land on the same millisecond. The shared fixture
/// `Tests/Conformance/aria_v2_instant_accept_set.json` pins both.
public enum AriaV2Instant {

    /// The instant `text` names, or nil when it is outside the accept set.
    ///
    /// `millis(_:fraction:)` is exact; this `Date` is `millis / 1000` as a
    /// Double, which is not exact for every millisecond. Kits narrow it back
    /// with `EpochMillis.from` (SubstrateTypes), which rounds and so recovers
    /// the millisecond, as does the SQLite timestamp writer.
    public static func date(_ text: String, fraction: Bool) -> Date? {
        guard let millis = millis(text, fraction: fraction) else { return nil }
        return Date(timeIntervalSince1970: Double(millis) / 1000)
    }

    /// `millis` rendered as `YYYY-MM-DDTHH:MM:SSZ` in UTC, sub-second part
    /// floored (Howard Hinnant's civil_from_days). Formatted by hand, not by a
    /// Foundation date formatter, so both ports pass temporal recall the same
    /// bound string.
    public static func utcSecondString(millis: Int64) -> String {
        let secs = millis >= 0 ? millis / 1000 : (millis - 999) / 1000
        let days = secs >= 0 ? secs / 86_400 : (secs - 86_399) / 86_400
        let sod = secs - days * 86_400
        let z = days + 719_468
        let era = (z >= 0 ? z : z - 146_096) / 146_097
        let doe = z - era * 146_097
        let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365
        let y = yoe + era * 400
        let doy = doe - (365 * yoe + yoe / 4 - yoe / 100)
        let mp = (5 * doy + 2) / 153
        let d = doy - (153 * mp + 2) / 5 + 1
        let m = mp < 10 ? mp + 3 : mp - 9
        let year = m <= 2 ? y + 1 : y
        return String(format: "%04lld-%02lld-%02lldT%02lld:%02lld:%02lldZ",
                      year, m, d, sod / 3600, (sod % 3600) / 60, sod % 60)
    }

    /// Epoch milliseconds of `text`, or nil when it is outside the accept set.
    public static func millis(_ text: String, fraction: Bool) -> Int64? {
        // Every accepted spelling is ASCII, so the grammar is read on bytes.
        let b = Array(text.utf8)
        func digit(_ i: Int) -> Int64? {
            guard i < b.count, b[i] >= 0x30, b[i] <= 0x39 else { return nil }
            return Int64(b[i] - 0x30)
        }
        func number(_ start: Int, _ width: Int) -> Int64? {
            var value: Int64 = 0
            for i in start..<(start + width) {
                guard let d = digit(i) else { return nil }
                value = value * 10 + d
            }
            return value
        }
        func byte(_ i: Int, _ c: UInt8) -> Bool { i < b.count && b[i] == c }

        // YYYY-MM-DDTHH:MM:SS occupies bytes 0-18.
        guard let year = number(0, 4), byte(4, 0x2D),          // '-'
              let month = number(5, 2), byte(7, 0x2D),
              let day = number(8, 2), byte(10, 0x54),          // 'T'
              let hour = number(11, 2), byte(13, 0x3A),        // ':'
              let minute = number(14, 2), byte(16, 0x3A),
              let second = number(17, 2)
        else { return nil }

        var i = 19
        var millis: Int64 = 0
        if byte(i, 0x2E) {                                     // '.'
            guard fraction else { return nil }
            i += 1
            let start = i
            while digit(i) != nil { i += 1 }
            guard i > start else { return nil }                // a point needs digits
            // The first three digits, right-padded: ".5" is 500 ms.
            for k in 0..<3 {
                millis = millis * 10 + (start + k < i ? digit(start + k)! : 0)
            }
        }

        let offsetSeconds: Int64
        if byte(i, 0x5A), i + 1 == b.count {                   // 'Z', last byte
            offsetSeconds = 0
        } else if byte(i, 0x2B) || byte(i, 0x2D) {             // '+' or '-'
            let sign: Int64 = b[i] == 0x2B ? 1 : -1
            let rest = b.count - (i + 1)
            let offsetHour: Int64
            let offsetMinute: Int64
            switch rest {
            case 2:                                            // +hh
                guard let h = number(i + 1, 2) else { return nil }
                offsetHour = h; offsetMinute = 0
            case 4:                                            // +hhmm
                guard let h = number(i + 1, 2), let m = number(i + 3, 2) else { return nil }
                offsetHour = h; offsetMinute = m
            case 5:                                            // +hh:mm
                guard let h = number(i + 1, 2), byte(i + 3, 0x3A), let m = number(i + 4, 2) else { return nil }
                offsetHour = h; offsetMinute = m
            default:
                return nil
            }
            guard offsetHour <= 23, offsetMinute <= 59 else { return nil }
            offsetSeconds = sign * (offsetHour * 3600 + offsetMinute * 60)
        } else {
            return nil                                         // a zone is required
        }

        let leap = (year % 4 == 0 && year % 100 != 0) || year % 400 == 0
        let maxDay: Int64
        switch month {
        case 1, 3, 5, 7, 8, 10, 12: maxDay = 31
        case 4, 6, 9, 11: maxDay = 30
        case 2: maxDay = leap ? 29 : 28
        default: return nil
        }
        guard day >= 1, day <= maxDay, hour <= 23, minute <= 59, second <= 59 else { return nil }

        // Days from 1970-01-01 in the proleptic Gregorian calendar (Howard
        // Hinnant's days_from_civil). The year is 0000-9999, so `y` is -1 for
        // January and February of 0000; Swift `/` truncates toward zero, which
        // is why the era division keeps the negative branch.
        let y = year - (month <= 2 ? 1 : 0)
        let era = (y >= 0 ? y : y - 399) / 400
        let yoe = y - era * 400
        let mp = month + (month > 2 ? -3 : 9)
        let doy = (153 * mp + 2) / 5 + day - 1
        let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy
        let days = era * 146_097 + doe - 719_468
        return (days * 86_400 + hour * 3600 + minute * 60 + second - offsetSeconds) * 1000 + millis
    }
}
