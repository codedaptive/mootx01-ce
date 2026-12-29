// ConfigJSONText+NumberWithinBounds.swift — the number-literal bounds check of the readability rule.

import Foundation

extension ConfigJSONText {

    /// Whether the number literal starting at `start` keeps `numberBounds`;
    /// `end` is set to the index just past it. A literal with no digit where one
    /// is due is left to the strict parse, which refuses it.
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
            // Zero. Written with an exponent (`0e1`, `0.00e5`), Swift's JSONDecoder refuses some forms that
            // serde_json reads as 0, so both ports refuse zero with an exponent. This library never decodes
            // with JSONDecoder; the refusal is kept so the verdict matches the shipped rule.
            return !hasExponent
        }
        return significant <= numberBounds.digits && abs(effective) <= numberBounds.exponent
    }
}
