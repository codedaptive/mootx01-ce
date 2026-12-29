import Foundation

extension ManifestJSONValue {
    /// Parses `data` as one JSON value (RFC 8259, UTF-8), keeping each number as its literal
    /// text, whatever its size or precision. A leading UTF-8 byte order mark is skipped. When an
    /// object repeats a key, the first value wins. Malformed input,
    /// invalid UTF-8 and nesting deeper than `maximumDepth` throw.
    static func parse(_ data: Data) throws -> ManifestJSONValue {
        var parser = ManifestJSONParser(bytes: Array(data))
        if parser.bytes.starts(with: [0xEF, 0xBB, 0xBF]) { parser.index = 3 }
        let value = try parser.value(depth: 0)
        parser.skipWhitespace()
        guard parser.index == parser.bytes.count else { throw CocoaError(.coderReadCorrupt) }
        return value
    }
}

private struct ManifestJSONParser {
    let bytes: [UInt8]
    var index = 0

    private var current: UInt8? { index < bytes.count ? bytes[index] : nil }

    mutating func skipWhitespace() { while let byte = current, [0x20, 0x09, 0x0A, 0x0D].contains(byte) { index += 1 } }

    /// The value at `index`; `depth` counts the arrays and objects around it, at most `maximumDepth`.
    mutating func value(depth: Int) throws -> ManifestJSONValue {
        skipWhitespace()
        switch current ?? 0 {
        case UInt8(ascii: "{") where depth < ManifestJSONValue.maximumDepth: return .object(try object(depth + 1))
        case UInt8(ascii: "[") where depth < ManifestJSONValue.maximumDepth: return .array(try array(depth + 1))
        case UInt8(ascii: "{"), UInt8(ascii: "["): throw CocoaError(.coderReadCorrupt)
        case UInt8(ascii: "\""): return .string(try string())
        case UInt8(ascii: "t"): try literal("true"); return .bool(true)
        case UInt8(ascii: "f"): try literal("false"); return .bool(false)
        case UInt8(ascii: "n"): try literal("null"); return .null
        default: return .number(try number())
        }
    }

    private mutating func object(_ depth: Int) throws -> [String: ManifestJSONValue] {
        index += 1
        var members: [String: ManifestJSONValue] = [:]
        skipWhitespace()
        if skip("}") { return members }
        repeat {
            skipWhitespace()
            let key = try string()
            skipWhitespace()
            guard skip(":") else { throw CocoaError(.coderReadCorrupt) }
            let member = try value(depth: depth)
            if members[key] == nil { members[key] = member }
        } while try separator(closing: "}")
        return members
    }

    private mutating func array(_ depth: Int) throws -> [ManifestJSONValue] {
        index += 1
        var elements: [ManifestJSONValue] = []
        skipWhitespace()
        if skip("]") { return elements }
        repeat { elements.append(try value(depth: depth)) } while try separator(closing: "]")
        return elements
    }

    /// Consumes the `,` before another member (true) or the closing bracket (false).
    private mutating func separator(closing: Unicode.Scalar) throws -> Bool {
        skipWhitespace()
        if skip(",") { return true }
        guard skip(closing) else { throw CocoaError(.coderReadCorrupt) }
        return false
    }

    private mutating func string() throws -> String {
        guard skip("\"") else { throw CocoaError(.coderReadCorrupt) }
        var text = ""
        while let byte = current, byte != UInt8(ascii: "\"") {
            guard byte >= 0x20 else { throw CocoaError(.coderReadCorrupt) }
            if skip("\\") { text.unicodeScalars.append(try escape()); continue }
            let start = index
            while let raw = current, raw >= 0x20, raw != UInt8(ascii: "\""), raw != UInt8(ascii: "\\") { index += 1 }
            guard let run = String(validating: bytes[start..<index], as: UTF8.self) else { throw CocoaError(.coderReadCorrupt) }
            text += run
        }
        guard skip("\"") else { throw CocoaError(.coderReadCorrupt) }
        return text
    }

    private static let escapes: [UInt8: Unicode.Scalar] = [
        UInt8(ascii: "\""): "\"", UInt8(ascii: "\\"): "\\", UInt8(ascii: "/"): "/", UInt8(ascii: "b"): "\u{08}",
        UInt8(ascii: "f"): "\u{0C}", UInt8(ascii: "n"): "\n", UInt8(ascii: "r"): "\r", UInt8(ascii: "t"): "\t",
    ]

    private mutating func escape() throws -> Unicode.Scalar {
        if skip("u") { return try unicodeEscape() }
        guard let scalar = current.flatMap({ Self.escapes[$0] }) else { throw CocoaError(.coderReadCorrupt) }
        index += 1
        return scalar
    }

    /// The scalar after `\u`: one code unit, or a surrogate pair; a lone surrogate throws.
    private mutating func unicodeEscape() throws -> Unicode.Scalar {
        var value = try hex4()
        if (0xD800..<0xDC00).contains(value) {
            guard skip("\\"), skip("u") else { throw CocoaError(.coderReadCorrupt) }
            let low = try hex4()
            guard (0xDC00..<0xE000).contains(low) else { throw CocoaError(.coderReadCorrupt) }
            value = 0x10000 + ((value - 0xD800) << 10) + (low - 0xDC00)
        }
        guard let scalar = Unicode.Scalar(value) else { throw CocoaError(.coderReadCorrupt) }
        return scalar
    }

    private mutating func hex4() throws -> UInt32 {
        var value: UInt32 = 0
        for _ in 0..<4 {
            guard let digit = current.flatMap({ Character(Unicode.Scalar($0)).hexDigitValue }) else { throw CocoaError(.coderReadCorrupt) }
            value = value << 4 | UInt32(digit)
            index += 1
        }
        return value
    }

    /// The number's literal text: `-`? int frac? exp?, as RFC 8259 spells it.
    private mutating func number() throws -> String {
        let start = index
        skip("-")
        if !skip("0") { try digits() }
        if skip(".") { try digits() }
        if skip("e") || skip("E") { _ = skip("+") || skip("-"); try digits() }
        return String(decoding: bytes[start..<index], as: UTF8.self)
    }

    private mutating func digits() throws {
        let start = index
        while let byte = current, (0x30...0x39).contains(byte) { index += 1 }
        guard index > start else { throw CocoaError(.coderReadCorrupt) }
    }

    private mutating func literal(_ word: String) throws {
        guard bytes[index...].starts(with: word.utf8) else { throw CocoaError(.coderReadCorrupt) }
        index += word.utf8.count
    }

    @discardableResult private mutating func skip(_ ascii: Unicode.Scalar) -> Bool {
        guard current == UInt8(ascii: ascii) else { return false }
        index += 1
        return true
    }
}
