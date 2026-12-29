import Foundation

extension CanonicalFactNormalizer {
    static func normalizeDateTime(_ value: String) -> DateValue? {
        guard let colon = value.firstIndex(of: ":") else { return nil }
        var start = colon
        while start > value.startIndex {
            let previous = value.index(before: start)
            guard value[previous].isASCII && value[previous].isNumber else { break }
            start = previous
        }
        guard start != colon && start != value.startIndex else { return nil }
        var dateText = String(value[..<start]).trimmingCharacters(in: .whitespaces)
        for connector in [" a las", " alle", " às", " à", " um", " at", "t"] {
            if dateText.hasSuffix(connector) {
                dateText = String(dateText.dropLast(connector.count)).trimmingCharacters(in: .whitespaces)
                break
            }
        }
        guard let date = normalizeDate(dateText), [.day, .monthDay].contains(date.precision) else { return nil }
        let rest = String(value[start...])
        let clockEnd = rest.firstIndex { !($0.isASCII && $0.isNumber) && $0 != ":" } ?? rest.endIndex
        let pieces = String(rest[..<clockEnd]).components(separatedBy: ":")
        guard (2...3).contains(pieces.count), (1...2).contains(pieces[0].count),
              pieces.dropFirst().allSatisfy({ $0.count == 2 }) else { return nil }
        let numbers = pieces.compactMap(Int.init)
        guard numbers.count == pieces.count, numbers[0] <= 23, numbers[1] <= 59,
              numbers.count < 3 || numbers[2] <= 59,
              let zone = normalizeZone(String(rest[clockEnd...]).trimmingCharacters(in: .whitespaces)) else { return nil }
        let clock = numbers.count == 3 ? String(format: "%02d:%02d:%02d", numbers[0], numbers[1], numbers[2])
            : String(format: "%02d:%02d", numbers[0], numbers[1])
        return DateValue(value: "\(date.value)T\(clock)\(zone)", precision: numbers.count == 3 ? .second : .minute)
    }

    private static func normalizeZone(_ input: String) -> String? {
        if input.isEmpty { return "" }
        if ["z", "utc", "gmt"].contains(input) { return "Z" }
        var zone = input
        for prefix in ["utc", "gmt"] where zone.hasPrefix(prefix) {
            zone = String(zone.dropFirst(prefix.count)).trimmingCharacters(in: .whitespaces)
            break
        }
        guard let parts = captures(#"^([+-])([0-9]{2}):([0-9]{2})$"#, zone),
              let hours = Int(parts[1]), let minutes = Int(parts[2]),
              hours <= 14, minutes <= 59, hours < 14 || minutes == 0 else { return nil }
        return zone
    }
}
