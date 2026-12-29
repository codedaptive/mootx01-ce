// Python splitlines and regex helpers for the complete representation grammar.

import Foundation

/// Python splitlines/regex helpers used only by the complete representation grammar.
enum CompleteText {
    struct ExpansionResult { let text: String; let error: ReferenceExpansionError? }
    static let refLegend = "Repeated-text notation: [[TSREF:n DEFINE]] introduces one exact line; [[TSREF:n REPEAT]] repeats that complete line at its current position.\n"
    static let notice = "Linked repeats show their original numeric link prefix before the reference; the reference still denotes the whole original entry.\n"
    static let timestampIntro = "Timestamp prefixes: [Tn HH:MM] means template Tn below with HH:MM substituted. Templates are JSON strings; decode escapes. No timezone is implied.\n"
    static let timestampBoundary = "--- Original-order text ---\n"
    static func strip(_ text: String) -> String {
        String(String.UnicodeScalarView(text.unicodeScalars.drop(while: isPythonWhitespace).reversed().drop(while: isPythonWhitespace).reversed()))
    }
    static func lines(_ text: String) -> [String] {
        let s = Array(text.unicodeScalars)
        var result: [String] = []; var start = 0; var i = 0
        while i < s.count {
            if [10, 11, 12, 13, 28, 29, 30, 133, 8232, 8233].contains(s[i].value) {
                if s[i].value == 13 && i + 1 < s.count && s[i + 1].value == 10 { i += 1 }
                result.append(s[start...i].asString()); start = i + 1
            }
            i += 1
        }
        if start < s.count { result.append(s[start...].asString()) }
        return result
    }
    struct Match {
        let groups: [String?]
        let end: String.Index
        subscript(_ index: Int) -> String { groups[index] ?? "" }
    }
    static func match(_ pattern: String, _ text: String) -> Match? {
        // Python's \s is the str.isspace() set. The explicit class below spells it out:
        // 0009-000D, 001C-0020, 0085, 00A0, 1680, 2000-200A, 2028, 2029, 202F, 205F, 3000.
        // That is the same set as isPythonWhitespace.
        let pythonPattern = pattern.replacingOccurrences(of: #"\s"#, with: #"[\x{0009}-\x{000D}\x{001C}-\x{0020}\x{0085}\x{00A0}\x{1680}\x{2000}-\x{200A}\x{2028}\x{2029}\x{202F}\x{205F}\x{3000}]"#)
        // The matching technique is not contractual (SPEC § 5.1, docs/reference/CONTEXTDISTILLLIB_SPEC.md),
        // so NSRegularExpression is used here.
        guard let regex = try? NSRegularExpression(pattern: pythonPattern),
              let m = regex.firstMatch(in: text, range: NSRange(text.startIndex..., in: text)),
              let r = Range(m.range, in: text) else { return nil }
        return Match(groups: (0..<m.numberOfRanges).map { Range(m.range(at: $0), in: text).map { String(text[$0]) } }, end: r.upperBound)
    }
    static func fence(_ line: String, state: inout String?, pattern: String = #"^\s*(`{3,}|~{3,})"#) -> Bool {
        guard let m = match(pattern, line) else { return false }
        let token = m[1]
        if let active = state {
            if token.first == active.first && token.count >= active.count && strip(String(line[m.end...])).isEmpty { state = nil }
        } else { state = token }
        return true
    }
}
