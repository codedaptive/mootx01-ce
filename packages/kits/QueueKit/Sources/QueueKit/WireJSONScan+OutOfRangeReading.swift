// WireJSONScan+OutOfRangeReading.swift
//
// The reading of a number JSONDecoder refused as out of a Double's range.

import Foundation

extension WireJSONScan {
    /// The reading of a number JSONDecoder refused as a Double, given its
    /// text (a JSON number the scan validated): ±0.0 when it underflows, nil
    /// (refused) when it overflows.
    ///
    /// Foundation refuses a Double only when the value is out of range, so
    /// the correctly rounded value is ±0 or ±infinity. `Double(String)` gives
    /// that reading for text up to 16384 bytes and returns nil beyond, so a
    /// longer text is decided by its decimal magnitude: the power of ten of
    /// its first nonzero digit plus its exponent, below zero an underflow,
    /// otherwise an overflow. All zero digits read as ±0.0. Called on an
    /// in-range text it would read wrong, so it must stay behind Foundation's
    /// refusal; the fixture row `ext_long_in_range` pins that.
    static func outOfRangeReading(_ text: String) -> Double? {
        if let v = Double(text) { return v.isFinite ? v : nil }
        let u = Array(text.utf8)
        var i = 0
        let negative = u.first == 0x2D
        if negative { i += 1 }
        var integerDigits = 0, lead: Int?
        while i < u.count, (0x30...0x39).contains(u[i]) {
            if lead == nil, u[i] != 0x30 { lead = integerDigits }
            integerDigits += 1; i += 1
        }
        // The power of ten of the first nonzero digit.
        var power: Int? = lead.map { integerDigits - 1 - $0 }
        if i < u.count, u[i] == 0x2E {
            i += 1
            var k = 0
            while i < u.count, (0x30...0x39).contains(u[i]) {
                if power == nil, u[i] != 0x30 { power = -(k + 1) }
                k += 1; i += 1
            }
        }
        var exponent = 0
        if i < u.count, u[i] == 0x65 || u[i] == 0x45 {
            i += 1
            var sign = 1
            if i < u.count, u[i] == 0x2B || u[i] == 0x2D { sign = u[i] == 0x2D ? -1 : 1; i += 1 }
            // Saturate at 2^60: far beyond any text length (which bounds
            // `power`), so the sign of power + exponent is still decided right,
            // and the multiply below cannot overflow Int.
            while i < u.count, (0x30...0x39).contains(u[i]) {
                exponent = min(exponent * 10 + Int(u[i] - 0x30), 1 << 60); i += 1
            }
            exponent *= sign
        }
        guard let power else { return negative ? -0.0 : 0.0 }
        // |power| is below the text length and |exponent| at most 2^60, so the
        // sum cannot overflow Int.
        return power + exponent < 0 ? (negative ? -0.0 : 0.0) : nil
    }
}
