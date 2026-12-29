// Timestamp-prefix templates outside fenced blocks.

import Foundation

extension CompleteText {
    static func mapUnfenced(_ source: String, replace: (String) -> String) -> String {
        var state: String?
        return lines(source).map { line in
            if fence(line, state: &state, pattern: #"^ {0,3}(`{3,}|~{3,})"#) || state != nil { return line }
            return replace(line)
        }.joined()
    }
    static func timestamps(_ source: String, count: (String) -> Int) -> String {
        guard !source.contains("[T"), !source.contains(timestampIntro), !source.contains(timestampBoundary) else { return source }
        let pattern = #"^(\d{4}-\d{2}-\d{2})T(\d{2}:\d{2})( \([^\n)]+\) — )"#
        var groups: [[UInt8]: Int] = [:]; var order: [String] = []
        _ = mapUnfenced(source) { line in
            if let m = match(pattern, line), !m[3].contains("HH:MM") {
                let key = m[1] + "THH:MM" + m[3]
                if groups[Array(key.utf8)] == nil { order.append(key) }
                groups[Array(key.utf8), default: 0] += 1
            }
            return line
        }
        var selected: [[UInt8]: Int] = [:]; var definitions = ""
        for template in order {
            let n = groups[Array(template.utf8)]!; let id = selected.count + 1
            let definition = "T\(id) = " + quote(template) + "\n"
            guard n >= 2, count(definition) + n * count("[T\(id) 00:00] ") < n * count(template.replacingOccurrences(of: "HH:MM", with: "00:00")) else { continue }
            selected[Array(template.utf8)] = id; definitions += definition
        }
        var changed = false
        let body = mapUnfenced(source) { line in
            guard let m = match(pattern, line), let id = selected[Array((m[1] + "THH:MM" + m[3]).utf8)] else { return line }
            changed = true
            return "[T\(id) \(m[2])] " + line[m.end...]
        }
        let candidate = timestampIntro + definitions + timestampBoundary + body
        return changed && count(candidate) < count(source) ? candidate : source
    }
    static func quote(_ text: String) -> String {
        var output = "\""
        for s in text.unicodeScalars {
            switch s.value {
            case 34: output += "\\\""
            case 92: output += "\\\\"
            case 8: output += "\\b"
            case 9: output += "\\t"
            case 10: output += "\\n"
            case 12: output += "\\f"
            case 13: output += "\\r"
            case 0..<32: output += String(format: "\\u%04x", s.value)
            default: output.unicodeScalars.append(s)
            }
        }
        return output + "\""
    }
}
