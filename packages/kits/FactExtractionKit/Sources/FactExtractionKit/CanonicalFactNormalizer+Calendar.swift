import Foundation

extension CanonicalFactNormalizer {
    static func captures(_ pattern: String, _ value: String) -> [String]? {
        guard let regex = try? NSRegularExpression(pattern: pattern),
              let match = regex.firstMatch(in: value, range: NSRange(value.startIndex..., in: value)) else { return nil }
        return (0..<match.numberOfRanges).compactMap { index in
            Range(match.range(at: index), in: value).map { String(value[$0]) }
        }.dropFirst().map { $0 }
    }

    static func validMonthDay(month: Int, day: Int) -> Bool {
        guard (1...12).contains(month) else { return false }
        let days = [31, 29, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31]
        return (1...days[month - 1]).contains(day)
    }

    static func validDate(year: Int, month: Int, day: Int) -> Bool {
        guard (1...9999).contains(year), validMonthDay(month: month, day: day) else { return false }
        if month != 2 || day != 29 { return true }
        return year.isMultiple(of: 400) || (year.isMultiple(of: 4) && !year.isMultiple(of: 100))
    }
}
