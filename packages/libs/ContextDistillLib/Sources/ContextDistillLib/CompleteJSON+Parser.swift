// The strict JSON parser behind the complete-form JSON transforms.

import Foundation

extension CompleteJSON {
    struct Parser {
        let bytes: [UInt8]; var i = 0
        mutating func whitespace() { while i < bytes.count && [9,10,13,32].contains(bytes[i]) { i += 1 } }
        mutating func take(_ b: UInt8) -> Bool { if i < bytes.count && bytes[i] == b { i += 1; return true }; return false }
        mutating func string() throws -> String {
            let start = i
            guard take(34) else { throw Invalid.json }
            var escape = false
            while i < bytes.count {
                let b = bytes[i]; i += 1
                if escape { escape = false; continue }
                if b == 92 { escape = true; continue }
                if b == 34 {
                    guard let value = try JSONSerialization.jsonObject(with: Data(bytes[start..<i]), options: [.fragmentsAllowed]) as? String else { throw Invalid.json }
                    return value
                }
            }
            throw Invalid.json
        }
        mutating func value(_ depth: Int = 0) throws -> Value {
            guard depth < 128 else { throw Invalid.json }; whitespace()
            guard i < bytes.count else { throw Invalid.json }
            if bytes[i] == 34 { return .string(try string()) }
            if take(123) {
                whitespace(); var fields: [Field] = []; var keys = Set<[UInt32]>()
                if take(125) { return .object(fields) }
                repeat {
                    whitespace(); let key = try string()
                    guard keys.insert(key.unicodeScalars.map(\.value)).inserted else { throw Invalid.json }
                    whitespace(); guard take(58) else { throw Invalid.json }
                    fields.append(Field(key: key, value: try value(depth + 1))); whitespace()
                    if take(125) { return .object(fields) }
                    guard take(44) else { throw Invalid.json }
                } while true
            }
            if take(91) {
                whitespace(); var values: [Value] = []
                if take(93) { return .array(values) }
                repeat {
                    values.append(try value(depth + 1)); whitespace()
                    if take(93) { return .array(values) }
                    guard take(44) else { throw Invalid.json }
                } while true
            }
            for (token, result) in [("true", Value.boolean(true)), ("false", .boolean(false)), ("null", .null)] {
                let literal = Array(token.utf8)
                if bytes[i...].starts(with: literal) { i += literal.count; return result }
            }
            let start = i; _ = take(45)
            guard i < bytes.count && (48...57).contains(bytes[i]) else { throw Invalid.json }
            if !take(48) { while i < bytes.count && (48...57).contains(bytes[i]) { i += 1 } }
            let number = String(decoding: bytes[start..<i], as: UTF8.self)
            guard number != "-0", number.filter({ $0 != "-" }).count <= 4300 else { throw Invalid.json }
            return .integer(number)
        }
    }
    static func parse(_ source: String) throws -> Value {
        var parser = Parser(bytes: Array(source.utf8)); let value = try parser.value(); parser.whitespace()
        guard parser.i == parser.bytes.count else { throw Invalid.json }; return value
    }
}
