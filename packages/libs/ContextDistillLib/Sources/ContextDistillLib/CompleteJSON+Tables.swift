// Packed-table JSON compaction of single lines and multi-line blocks.

import Foundation

extension CompleteJSON {
    static func tables(_ source: String, count: (String) -> Int) -> String {
        var state: String?; var out = ""
        for line in lines(source) {
            if fence(line, pattern: #"^\s*(`{3,}|~{3,})"#, state: &state) || state != nil { out += line; continue }
            let text = strip(line)
            if (text.hasPrefix("{") || text.hasPrefix("[")), let value = try? parse(text), let encoded = try? encode(value), encoded != value {
                out += legend + dump(encoded) + ending(line)
            } else { out += line }
        }
        return count(out) < count(source) ? out : source
    }
    static func blocks(_ source: String, count: (String) -> Int) -> String {
        let ls = lines(source); var out = ""; var state: String?; var i = 0
        while i < ls.count {
            let line = ls[i]; let marked = fence(line, pattern: #"^\s{0,3}(`{3,}|~{3,})"#, state: &state)
            let stripped = String(line.drop(while: { $0 == " " || $0 == "\t" }))
            if marked || state != nil || !(stripped.hasPrefix("{") || stripped.hasPrefix("[")) { out += line; i += 1; continue }
            var stack: [Unicode.Scalar] = []; var quoted = false; var escaped = false; var end: String.Index?; var original = ""; var malformed = false
            var j = i
            while j < ls.count && end == nil && !malformed {
                let base = original.endIndex; original += ls[j]
                var p = j == i ? original.unicodeScalars.index(original.startIndex, offsetBy: line.unicodeScalars.count - stripped.unicodeScalars.count) : base
                while p < original.endIndex {
                    let c = original.unicodeScalars[p]; let next = original.unicodeScalars.index(after: p)
                    if quoted { if escaped { escaped = false } else if c == "\\" { escaped = true } else if c == "\"" { quoted = false } }
                    else if c == "\"" { quoted = true }
                    else if c == "{" || c == "[" { stack.append(c) }
                    else if c == "}" || c == "]" {
                        if stack.popLast() != (c == "}" ? "{" : "[") { malformed = true; break }
                        if stack.isEmpty { end = next; break }
                    }; p = next
                }; j += 1
            }
            guard let end, !malformed else { out += ls[i...].joined(); break }
            if strip(String(original[end...])).isEmpty, let value = try? parse(strip(String(original[..<end]))), let encoded = try? encode(value) {
                let replacement = (encoded == value ? "" : legend) + dump(encoded) + ending(original)
                out += count(replacement) < count(original) ? replacement : original
            } else { out += original }; i = j
        }
        return count(out) < count(source) ? out : source
    }

    private static func encode(_ value: Value) throws -> Value {
        switch value {
        case let .object(fs):
            guard value["$packedTable"] == nil else { throw Invalid.json }
            return .object(try fs.map { Field(key: $0.key, value: try encode($0.value)) })
        case let .array(vs):
            if vs.count >= 3, let first = vs[0].fields, !first.isEmpty,
               vs.allSatisfy({ $0.fields?.map { Array($0.key.unicodeScalars) } == first.map { Array($0.key.unicodeScalars) } }) {
                guard !first.contains(where: { $0.key == "$packedTable" }) else { throw Invalid.json }
                return object([("$packedTable", object([("columns", .array(first.map { .string($0.key) })),
                    ("rows", .array(try vs.map { .array(try $0.fields!.map { try encode($0.value) }) }))]))])
            }
            return .array(try vs.map(encode))
        default: return value
        }
    }
}
