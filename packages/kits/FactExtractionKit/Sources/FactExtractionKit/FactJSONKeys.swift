import Foundation

/// Duplicate object keys in a JSON text. Foundation keeps a repeated key's
/// first value and serde_json its last, so a pinned file that repeats a key
/// would mean two things; both ports refuse it instead. Keys are compared
/// after JSON unescaping, as UTF-8 bytes. Rust: `json_has_duplicate_keys`.
public enum FactJSONKeys {
    /// The deepest container nesting a file both ports read may use
    /// (`wellFormed`): serde_json refuses nesting past 128 and Foundation reads
    /// deeper, so the ports would disagree there; these files nest a few
    /// levels. Rust: `JSON_MAXIMUM_NESTING`.
    public static let maximumNesting = 64

    /// The number literals `wellFormed` accepts: at most `digits`
    /// significant digits (every digit from the first nonzero one, across the
    /// integer and the fraction); at most `length` digit characters in the
    /// integer and fraction together (24, including leading zeros; excluding
    /// the sign, decimal point, and exponent characters); with an exponent, at
    /// most `digits` digit characters and an exponent of at most
    /// `exponentCharacters` characters with its sign, and never a zero
    /// (`0e1`); and an exponent literal and an effective decimal exponent (the
    /// power of ten of the first nonzero digit) within ±`exponent`.
    /// Measured against Foundation and serde_json over generated sweeps of a
    /// few hundred thousand literals, both parsers
    /// give the same accept or refuse verdict on every literal inside these
    /// bounds. Foundation's `JSONSerialization` still rounds some accepted
    /// literals of 19 or more digits one ulp away from the correct value, so
    /// Swift reads a float both ports must agree on through `JSONDecoder`
    /// (`FactJudgeDefaults`), which rounds correctly, as serde_json does. Rust:
    /// `JSON_NUMBER_DIGITS`, `JSON_NUMBER_LENGTH`, `JSON_NUMBER_EXPONENT`,
    /// `JSON_NUMBER_EXPONENT_CHARACTERS`.
    public static let numberBounds = (digits: 17, length: 24, exponent: 300, exponentCharacters: 4)

    /// Whether the number literal starting at `start` keeps `numberBounds`;
    /// `end` is set to the index just past it. A literal with no digit where
    /// one is due is left to the strict parse, which refuses it.
    static func numberWithinBounds(_ bytes: [UInt8], from start: Int, end: inout Int) -> Bool {
        func isDigit(_ i: Int) -> Bool { i < bytes.count && bytes[i] >= 0x30 && bytes[i] <= 0x39 }
        var i = start
        if i < bytes.count, bytes[i] == UInt8(ascii: "-") { i += 1 }
        var integer: [UInt8] = []
        while isDigit(i) { integer.append(bytes[i]); i += 1 }
        var fraction: [UInt8] = []
        if i < bytes.count, bytes[i] == UInt8(ascii: ".") { i += 1; while isDigit(i) { fraction.append(bytes[i]); i += 1 } }
        var exponent = 0, exponentCharacters = 0, hasExponent = false
        if i < bytes.count, bytes[i] == UInt8(ascii: "e") || bytes[i] == UInt8(ascii: "E") {
            i += 1
            hasExponent = true
            let exponentStart = i
            defer { exponentCharacters = i - exponentStart }
            var negative = false
            if i < bytes.count, bytes[i] == UInt8(ascii: "+") || bytes[i] == UInt8(ascii: "-") { negative = bytes[i] == UInt8(ascii: "-"); i += 1 }
            // Saturating: any exponent past 10^6 is out of bounds whatever its digits.
            while isDigit(i) { exponent = min(exponent * 10 + Int(bytes[i] - 0x30), 1_000_000); i += 1 }
            if negative { exponent = -exponent }
        }
        end = i
        guard abs(exponent) <= numberBounds.exponent, integer.count + fraction.count <= numberBounds.length else { return false }
        // With an exponent, Foundation refuses some literals past 17 digit characters, and any exponent written
        // in more than 4 characters with its sign (`1e+0300`), that serde_json reads.
        if hasExponent, exponentCharacters > numberBounds.exponentCharacters
            || integer.count + fraction.count > numberBounds.digits { return false }
        let significantInteger = integer.drop(while: { $0 == 0x30 })
        let effective: Int, significant: Int
        if !significantInteger.isEmpty {
            effective = significantInteger.count - 1 + exponent
            significant = significantInteger.count + fraction.count
        } else if let first = fraction.firstIndex(where: { $0 != 0x30 }) {
            effective = exponent - (first + 1)
            significant = fraction.count - first
        } else {
            // Zero. Written with an exponent (`0e1`, `0.00e5`), Swift's `JSONDecoder` refuses some forms that
            // serde_json reads as 0, so both ports refuse zero with an exponent.
            return !hasExponent
        }
        return significant <= numberBounds.digits && abs(effective) <= numberBounds.exponent
    }
}
