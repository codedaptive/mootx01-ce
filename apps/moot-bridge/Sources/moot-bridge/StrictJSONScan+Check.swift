import Foundation

// Stays whole past 150 lines: `check` is one function, and the private `overflows` and `decimalExponent` it calls must share its file (small-files rule 3).

extension StrictJSONScan {
    /// Checks that `data` is strict RFC 8259 JSON in UTF-8. Throws an `MCPError` that
    /// names the refusal and its byte offset. The message does not repeat the frame's text.
    static func check(_ data: Data) throws {
        let b = [UInt8](data)
        let n = b.count
        func refuse(_ what: String, at offset: Int) -> MCPError {
            MCPError(description: "\(what) at byte \(offset)")
        }
        func isDigit(_ c: UInt8) -> Bool { (0x30...0x39).contains(c) }
        if n >= 3, b[0] == 0xEF, b[1] == 0xBB, b[2] == 0xBF {
            throw refuse("a UTF-8 byte-order mark", at: 0)
        }
        var i = 0
        // One entry per open container: true for an array, false for an object.
        var stack: [Bool] = []

        func skipWhitespace() {
            while i < n, b[i] == 0x20 || b[i] == 0x09 || b[i] == 0x0A || b[i] == 0x0D { i += 1 }
        }
        func skipDigits() -> Int {
            let start = i
            while i < n, isDigit(b[i]) { i += 1 }
            return i - start
        }
        func hex4(_ k: Int) throws -> UInt32 {
            guard k + 4 <= n else { throw refuse("a short \\u escape", at: k) }
            var v: UInt32 = 0
            for p in k..<k + 4 {
                let d: UInt32
                switch b[p] {
                case 0x30...0x39: d = UInt32(b[p] - 0x30)
                case 0x41...0x46: d = UInt32(b[p] - 0x41 + 10)
                case 0x61...0x66: d = UInt32(b[p] - 0x61 + 10)
                default: throw refuse("a bad \\u escape", at: p)
                }
                v = v << 4 | d
            }
            return v
        }
        /// A string at `i` (the opening quote). Validated, not decoded.
        func readString() throws {
            let start = i
            i += 1
            while true {
                guard i < n else { throw refuse("an unterminated string", at: start) }
                let c = b[i]
                if c == 0x22 { i += 1; return }
                if c < 0x20 { throw refuse("a control character in a string", at: i) }
                if c == 0x5C {
                    guard i + 1 < n else { throw refuse("an unterminated escape", at: i) }
                    switch b[i + 1] {
                    case 0x22, 0x5C, 0x2F, 0x62, 0x66, 0x6E, 0x72, 0x74:
                        i += 2
                    case 0x75:
                        let escapeStart = i
                        let first = try hex4(i + 2)
                        i += 6
                        if (0xD800...0xDBFF).contains(first) {
                            // A high surrogate must be followed by an escaped low surrogate.
                            guard i + 1 < n, b[i] == 0x5C, b[i + 1] == 0x75 else {
                                throw refuse("a lone surrogate escape", at: escapeStart)
                            }
                            let second = try hex4(i + 2)
                            guard (0xDC00...0xDFFF).contains(second) else {
                                throw refuse("a lone surrogate escape", at: escapeStart)
                            }
                            i += 6
                        } else if (0xDC00...0xDFFF).contains(first) {
                            throw refuse("a lone surrogate escape", at: escapeStart)
                        }
                    default:
                        throw refuse("a bad escape", at: i)
                    }
                    continue
                }
                if c < 0x80 { i += 1; continue }
                // One UTF-8 sequence: no overlong form, no surrogate, at most U+10FFFF.
                let length: Int, lo: UInt8, hi: UInt8
                switch c {
                case 0xC2...0xDF: length = 2; lo = 0x80; hi = 0xBF
                case 0xE0: length = 3; lo = 0xA0; hi = 0xBF
                case 0xE1...0xEC, 0xEE...0xEF: length = 3; lo = 0x80; hi = 0xBF
                case 0xED: length = 3; lo = 0x80; hi = 0x9F
                case 0xF0: length = 4; lo = 0x90; hi = 0xBF
                case 0xF1...0xF3: length = 4; lo = 0x80; hi = 0xBF
                case 0xF4: length = 4; lo = 0x80; hi = 0x8F
                default: throw refuse("bytes that are not UTF-8", at: i)
                }
                guard i + length <= n, (lo...hi).contains(b[i + 1]),
                      (i + 2..<i + length).allSatisfy({ (0x80...0xBF).contains(b[$0]) })
                else { throw refuse("bytes that are not UTF-8", at: i) }
                i += length
            }
        }
        func readKey() throws {
            skipWhitespace()
            guard i < n, b[i] == 0x22 else { throw refuse("an object key that is not a string", at: i) }
            try readString()
            skipWhitespace()
            guard i < n, b[i] == 0x3A else { throw refuse("a missing colon", at: i) }
            i += 1
        }
        func literal(_ word: String) throws {
            let w = Array(word.utf8)
            guard i + w.count <= n, Array(b[i..<i + w.count]) == w else {
                throw refuse("an unknown literal", at: i)
            }
            i += w.count
        }
        func readNumber() throws {
            let start = i
            if b[i] == 0x2D { i += 1 }
            guard i < n, isDigit(b[i]) else { throw refuse("a malformed number", at: start) }
            // A leading zero ends the integer part, so `01` is not one number.
            if b[i] == 0x30 { i += 1 } else { _ = skipDigits() }
            if i < n, b[i] == 0x2E {
                i += 1
                guard skipDigits() > 0 else { throw refuse("a malformed number", at: start) }
            }
            if i < n, b[i] == 0x65 || b[i] == 0x45 {
                i += 1
                if i < n, b[i] == 0x2B || b[i] == 0x2D { i += 1 }
                guard skipDigits() > 0 else { throw refuse("a malformed number", at: start) }
            }
            if overflows(String(decoding: b[start..<i], as: UTF8.self)) {
                throw refuse("a number beyond the range of a double", at: start)
            }
        }

        var expectValue = true
        while true {
            skipWhitespace()
            if expectValue {
                guard i < n else { throw refuse("a missing value", at: i) }
                switch b[i] {
                case 0x7B, 0x5B:  // { [
                    guard stack.count < maxNesting else {
                        throw refuse("nesting deeper than \(maxNesting)", at: i)
                    }
                    let isArray = b[i] == 0x5B
                    i += 1
                    skipWhitespace()
                    if i < n, b[i] == (isArray ? 0x5D : 0x7D) {
                        // An empty container opens and closes at once, so nothing is pushed.
                        i += 1
                        expectValue = false
                        continue
                    }
                    stack.append(isArray)
                    if !isArray { try readKey() }
                    continue
                case 0x22: try readString()
                case 0x74: try literal("true")
                case 0x66: try literal("false")
                case 0x6E: try literal("null")
                case 0x2D, 0x30...0x39: try readNumber()
                default: throw refuse("a byte that does not start a value", at: i)
                }
                expectValue = false
                continue
            }
            guard let isArray = stack.last else {
                guard i == n else { throw refuse("content after the value", at: i) }
                return
            }
            guard i < n else { throw refuse("an unclosed container", at: i) }
            let closer: UInt8 = isArray ? 0x5D : 0x7D
            if b[i] == 0x2C {
                i += 1
                skipWhitespace()
                if i < n, b[i] == closer { throw refuse("a trailing comma", at: i) }
                if !isArray { try readKey() }
                expectValue = true
            } else if b[i] == closer {
                i += 1
                stack.removeLast()
            } else {
                throw refuse("a missing comma or closing bracket", at: i)
            }
        }
    }

    /// True when a JSON number does not read as a finite Double. serde_json refuses an
    /// out-of-range number (R12, R13) and Foundation does not, so the scan decides it.
    /// Underflow is not refused: `1e-400` reads as zero in both parsers (A2). `Double(String)`
    /// returns nil for underflow as well as overflow, so a nil read is resolved by the
    /// decimal exponent: a number of at least 1 that cannot be read is too large.
    private static func overflows(_ text: String) -> Bool {
        guard let value = Double(text) else { return decimalExponent(of: text) >= 0 }
        return !value.isFinite
    }

    /// The power of ten of the leading nonzero digit of a JSON number: 3 for `1.5e3`, -3 for
    /// `0.001`, -400 for `1e-400`. Zero has no leading digit and gives `Int.min`. The exponent
    /// digits stop accumulating at 10^8, so a very long exponent cannot overflow the sum.
    private static func decimalExponent(of text: String) -> Int {
        var digitCount = 0  // mantissa digits read so far, integer and fraction together
        var pointAt = -1  // digitCount when the decimal point was read; -1 if there is none
        var leading = -1  // index among the mantissa digits of the first nonzero digit
        var exponent = 0
        var exponentNegative = false
        var inExponent = false
        for byte in text.utf8 {
            switch byte {
            case 0x30...0x39:
                let digit = Int(byte - 0x30)
                if inExponent {
                    if exponent < 100_000_000 { exponent = exponent * 10 + digit }
                } else {
                    if digit != 0 && leading < 0 { leading = digitCount }
                    digitCount += 1
                }
            case 0x2E:
                pointAt = digitCount
            case 0x65, 0x45:
                inExponent = true
            case 0x2D:
                if inExponent { exponentNegative = true }
            default:
                break  // a leading minus of the mantissa, or the plus of an exponent
            }
        }
        guard leading >= 0 else { return Int.min }
        if pointAt < 0 { pointAt = digitCount }
        let leadingPower = pointAt - leading - 1
        return leadingPower + (exponentNegative ? -exponent : exponent)
    }
}
