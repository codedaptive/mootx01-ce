import Foundation

extension ReceivedJSON {
    /// Whether the token at `start` is an Int64 integer literal: an
    /// optional minus and `0` or a digit 1 to 9 followed by digits, with no
    /// fraction, no exponent, no leading zero and no `-0`, between
    /// -9223372036854775808 and 9223372036854775807. The range is checked
    /// here, so an out-of-range or `-0` literal is refused. A 19-digit bitmap
    /// inside the range passes.
    static func isIntegerLiteral(_ bytes: [UInt8], from start: Int) -> Bool {
        var index = start
        let negative = bytes[index] == UInt8(ascii: "-")
        if negative { index += 1 }
        let digits = index
        while index < bytes.count, (UInt8(ascii: "0")...UInt8(ascii: "9")).contains(bytes[index]) { index += 1 }
        // The literal ends at a delimiter; `.`, `e`, `E` or any other byte
        // here means it is not an integer.
        guard index > digits, index == bytes.count || [0x20, 0x09, 0x0A, 0x0D, UInt8(ascii: ","), UInt8(ascii: "}"),
                                                       UInt8(ascii: "]")].contains(bytes[index]) else { return false }
        let literal = bytes[digits..<index]
        if literal.first == UInt8(ascii: "0") { return literal.count == 1 && !negative }
        // Equal-length digit strings compare as numbers.
        let limit = Array((negative ? "9223372036854775808" : "9223372036854775807").utf8)
        return literal.count < limit.count || (literal.count == limit.count && !literal.lexicographicallyPrecedes(limit, by: >))
    }

    /// A key's text, quotes included, unescaped. A key with no backslash is
    /// its bytes; one with an escape goes through `JSONSerialization`, as in
    /// `FactJSONKeys.hasDuplicate`, so an escaped spelling such as
    /// `"canonical\u0056alues"` is `canonicalValues` for the position match
    /// too.
    static func decodedKey(_ quoted: ArraySlice<UInt8>) -> String? {
        if !quoted.contains(UInt8(ascii: "\\")) {
            return String(validating: quoted.dropFirst().dropLast(), as: UTF8.self)
        }
        return (try? JSONSerialization.jsonObject(with: Data(quoted), options: .fragmentsAllowed)) as? String
    }

    /// Whether a position's step admits a path step: `anyKey` admits every
    /// key, `anyIndex` every index, any other step only itself.
    static func matches(_ step: Step, _ actual: Step) -> Bool {
        switch (step, actual) {
        case (.anyKey, .key), (.anyIndex, .index): true
        default: step == actual
        }
    }
}
