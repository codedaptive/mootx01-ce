import Foundation

extension JsonSeedFile {
    /// Schema v1 event_time parser: UTC ISO8601 with a REQUIRED trailing
    /// "Z". Exactly two shapes are accepted — `YYYY-MM-DDTHH:MM:SSZ` and
    /// `YYYY-MM-DDTHH:MM:SS.fffZ` (milliseconds, exactly 3 fraction
    /// digits). Offset forms ("+02:00") and other fraction widths are
    /// rejected even though Foundation could parse some of them, because every
    /// port must accept the byte-identical input set. The two shapes above are the
    /// pinned contract.
    static func parseUTCISO8601(_ s: String) -> Date? {
        // Shape pin: 20 chars plain, or 24 chars with ".fff" at index 19.
        guard s.hasSuffix("Z") else { return nil }
        let chars = Array(s)
        // ASCII-only digit check. Character.isNumber accepts Unicode numeric characters (fullwidth,
        // Arabic-Indic, etc.) that then crash Int(String(...)) with a force-
        // unwrap failure. The ASCII predicate is exact: only '0'–'9'.
        let isASCIIDigit: (Character) -> Bool = { $0 >= "0" && $0 <= "9" }
        switch s.count {
        case 20:
            break
        case 24:
            guard chars[19] == "." else { return nil }
            guard chars[20...22].allSatisfy(isASCIIDigit) else { return nil }
        default:
            return nil
        }
        // Component and calendar validation is explicit rather than delegated to
        // ISO8601DateFormatter, which leniently rolls invalid dates over (2026-02-30
        // parses as March 2). A rigid schema rejects them; every port applies these checks.
        guard chars[4] == "-", chars[7] == "-", chars[10] == "T",
              chars[13] == ":", chars[16] == ":" else { return nil }
        let digitIndexes = [0, 1, 2, 3, 5, 6, 8, 9, 11, 12, 14, 15, 17, 18]
        guard digitIndexes.allSatisfy({ isASCIIDigit(chars[$0]) }) else { return nil }
        func field(_ range: ClosedRange<Int>) -> Int? {
            Int(String(chars[range]))
        }
        guard let year = field(0...3), let month = field(5...6), let day = field(8...9),
              let hour = field(11...12), let minute = field(14...15), let second = field(17...18)
        else { return nil }
        guard (1...12).contains(month), hour <= 23, minute <= 59, second <= 59 else {
            return nil
        }
        let leap = (year % 4 == 0 && year % 100 != 0) || year % 400 == 0
        let daysInMonth = [31, leap ? 29 : 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31]
        guard (1...daysInMonth[month - 1]).contains(day) else { return nil }

        let fmt = ISO8601DateFormatter()
        fmt.formatOptions = s.count == 24
            ? [.withInternetDateTime, .withFractionalSeconds]
            : [.withInternetDateTime]
        return fmt.date(from: s)
    }
}
