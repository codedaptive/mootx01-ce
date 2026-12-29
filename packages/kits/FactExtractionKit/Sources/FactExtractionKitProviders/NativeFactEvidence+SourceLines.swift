import FactExtractionKit
import Foundation

extension NativeFactEvidence {
    static func sourceLines(_ source: String) -> [SourceLine] {
        var offset = 0
        return source.components(separatedBy: "\n").map { original in
            defer { offset += original.utf8.count + 1 }
            var body = timestampBody(original.trimmingCharacters(in: .whitespacesAndNewlines))
            var speaker: String?
            if let colon = body.firstIndex(of: ":") {
                var label = String(body[..<colon])
                while label.last == " " || label.last == "\u{00a0}" { label.removeLast() }
                if name(label) {
                    speaker = label
                    body = timestampBody(String(body[body.index(after: colon)...]).trimmingCharacters(in: .whitespaces))
                }
            }
            return SourceLine(body: body, speaker: speaker, start: offset, end: offset + original.utf8.count)
        }
    }

    /// Only the documented ISO timestamp envelope is removed for matching.
    /// Byte offsets and evidence always refer to the unmodified source.
    private static func timestampBody(_ line: String) -> String {
        guard let delimiter = line.range(of: " — ") else { return line }
        var stamp = String(line[..<delimiter.lowerBound])
        if let location = stamp.range(of: " (") {
            guard stamp.hasSuffix(")") else { return line }
            let place = stamp[location.upperBound..<stamp.index(before: stamp.endIndex)]
            guard !place.isEmpty, place.count <= 120, !place.contains(where: { $0 == "(" || $0 == ")" || $0.isNewline }) else { return line }
            stamp = String(stamp[..<location.lowerBound])
        }
        let pattern = #"^([0-9]{4})-([0-9]{2})-([0-9]{2})(?:T([0-9]{2}):([0-9]{2})(?::([0-9]{2})(?:\.[0-9]{1,9})?)?(?:Z|[+-][0-9]{2}:[0-9]{2})?)?$"#
        guard let regex = try? NSRegularExpression(pattern: pattern),
              let match = regex.firstMatch(in: stamp, range: NSRange(stamp.startIndex..., in: stamp)) else { return line }
        func number(_ index: Int) -> Int? { Range(match.range(at: index), in: stamp).flatMap { Int(stamp[$0]) } }
        guard let year = number(1), let month = number(2), let day = number(3), year > 0, (1...12).contains(month) else { return line }
        let leap = year % 400 == 0 || (year % 4 == 0 && year % 100 != 0)
        let days = [31, leap ? 29 : 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31]
        guard (1...days[month - 1]).contains(day), (number(4) ?? 0) < 24,
              (number(5) ?? 0) < 60, (number(6) ?? 0) < 60 else { return line }
        if stamp.count > 10, let sign = stamp.dropFirst(10).lastIndex(where: { $0 == "+" || $0 == "-" }) {
            let zone = stamp[stamp.index(after: sign)...].split(separator: ":")
            guard zone.count == 2, let hour = Int(zone[0]), let minute = Int(zone[1]), hour < 24, minute < 60 else { return line }
        }
        return String(line[delimiter.upperBound...]).trimmingCharacters(in: .whitespaces)
    }
}
