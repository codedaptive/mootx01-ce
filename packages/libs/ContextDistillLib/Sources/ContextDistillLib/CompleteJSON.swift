// Ordered, strict JSON value model and line helpers for the complete-form JSON transforms.

import Foundation

/// Ordered, strict JSON transforms used by CompleteContentReducer.
enum CompleteJSON {
    static let legend = "Compact JSON: $packedTable contains columns and rows. Each row is one object; values match columns in order. All other JSON is unchanged.\n"
    static let declarationLegend = "$swiftDeclarations rows follow columns. Original kind and name fields are duplicated in each Swift signature; originalColumns records their original positions. Kind is the declaration keyword; name is its following identifier, or empty for init and non-identifier func names. No declaration text is omitted.\n"
    struct Field: Equatable { let key: String; let value: Value }
    indirect enum Value: Equatable {
        case object([Field]), array([Value]), string(String), integer(String), boolean(Bool), null
        var fields: [Field]? { if case let .object(v) = self { return v }; return nil }
        var items: [Value]? { if case let .array(v) = self { return v }; return nil }
        var string: String? { if case let .string(v) = self { return v }; return nil }
        subscript(_ key: String) -> Value? { fields?.first { $0.key.unicodeScalars.elementsEqual(key.unicodeScalars) }?.value }
    }
    enum Invalid: Error { case json }

    private static func quote(_ text: String) -> String {
        var out = "\""
        for s in text.unicodeScalars {
            switch s.value {
            case 34: out += "\\\""
            case 92: out += "\\\\"
            case 8: out += "\\b"
            case 9: out += "\\t"
            case 10: out += "\\n"
            case 12: out += "\\f"
            case 13: out += "\\r"
            case 0..<32: out += String(format: "\\u%04x", s.value)
            default: out.unicodeScalars.append(s)
            }
        }
        return out + "\""
    }
    static func dump(_ v: Value) -> String {
        switch v {
        case let .object(fs): return "{" + fs.map { quote($0.key) + ":" + dump($0.value) }.joined(separator: ",") + "}"
        case let .array(vs): return "[" + vs.map(dump).joined(separator: ",") + "]"
        case let .string(s): return quote(s)
        case let .integer(n): return n
        case let .boolean(b): return b ? "true" : "false"
        case .null: return "null"
        }
    }
    static func object(_ pairs: [(String, Value)]) -> Value { .object(pairs.map { Field(key: $0.0, value: $0.1) }) }

    static func strip(_ s: String) -> String { String(String.UnicodeScalarView(s.unicodeScalars.drop(while: isPythonWhitespace).reversed().drop(while: isPythonWhitespace).reversed())) }
    static func lines(_ s: String) -> [String] {
        let a = Array(s.unicodeScalars); var result: [String] = []; var start = 0; var i = 0
        while i < a.count {
            if [10,11,12,13,28,29,30,133,8232,8233].contains(a[i].value) {
                if a[i].value == 13 && i + 1 < a.count && a[i+1].value == 10 { i += 1 }
                result.append(String(String.UnicodeScalarView(a[start...i]))); start = i + 1
            }; i += 1
        }
        if start < a.count { result.append(String(String.UnicodeScalarView(a[start...]))) }; return result
    }
    /// Preserve every recognized splitlines boundary, including CRLF as a pair.
    /// A removed non-LF terminator would join the JSON value to following prose.
    static func ending(_ text: String) -> String {
        let suffix = Array(text.unicodeScalars.suffix(2))
        if suffix == ["\r", "\n"] { return "\r\n" }
        guard let last = suffix.last,
              [10,11,12,13,28,29,30,133,8232,8233].contains(last.value) else { return "" }
        return String(last)
    }
    static func fence(_ line: String, pattern: String, state: inout String?) -> Bool {
        let pythonPattern = pattern.replacingOccurrences(of: #"\s"#, with: #"[\s\x{001c}-\x{001f}]"#)
        guard let range = line.range(of: pythonPattern, options: .regularExpression) else { return false }
        let token = String(line[range]).filter { $0 == "`" || $0 == "~" }
        if let previous = state {
            if token.first == previous.first && token.count >= previous.count && strip(String(line[range.upperBound...])).isEmpty { state = nil }
        } else { state = token }; return true
    }
}
