extension ReceivedJSON {
    /// One JSON string, from its opening quote: where it ends and what it
    /// holds after unescaping.
    struct ScannedString {
        /// The index of the closing quote, or the byte count when the string
        /// is not closed (the decoder refuses that).
        var end: Int
        var isASCII = true
        var hasConfusable = false
    }

    /// The UTF-8 bytes of each confusable scalar, for raw (unescaped) text.
    private static let confusableUTF8 = confusableKeyScalars.map { Array(String($0).utf8) }

    /// Scans the string whose opening quote is at `start` (rule 2): nil when
    /// it holds a bad escape. Records whether its text after unescaping is
    /// ASCII and whether it holds a confusable scalar (rule 3).
    static func scanString(_ bytes: [UInt8], from start: Int) -> ScannedString? {
        var scanned = ScannedString(end: bytes.count)
        var index = start + 1
        while index < bytes.count {
            let byte = bytes[index]
            if byte == UInt8(ascii: "\"") {
                scanned.end = index
                return scanned
            }
            if byte == UInt8(ascii: "\\") {
                // An escape at the very end leaves the string unclosed; the
                // decoder refuses it.
                guard index + 1 < bytes.count else { return scanned }
                switch bytes[index + 1] {
                case UInt8(ascii: "\""), UInt8(ascii: "\\"), UInt8(ascii: "/"), UInt8(ascii: "b"), UInt8(ascii: "f"),
                     UInt8(ascii: "n"), UInt8(ascii: "r"), UInt8(ascii: "t"):
                    index += 2
                case UInt8(ascii: "u"):
                    guard let unit = hex4(bytes, at: index + 2) else { return nil }
                    switch unit {
                    case 0xD800...0xDBFF:
                        // A high surrogate must be followed by a low one.
                        guard index + 7 < bytes.count, bytes[index + 6] == UInt8(ascii: "\\"),
                              bytes[index + 7] == UInt8(ascii: "u"), let low = hex4(bytes, at: index + 8),
                              (0xDC00...0xDFFF).contains(low) else { return nil }
                        scanned.isASCII = false
                        index += 12
                    case 0xDC00...0xDFFF:
                        return nil
                    default:
                        if unit > 0x7F { scanned.isASCII = false }
                        if confusableKeyScalars.contains(where: { $0.value == unit }) { scanned.hasConfusable = true }
                        index += 6
                    }
                default:
                    return nil
                }
                continue
            }
            if byte > 0x7F {
                scanned.isASCII = false
                if confusableUTF8.contains(where: { bytes[index...].starts(with: $0) }) { scanned.hasConfusable = true }
            }
            index += 1
        }
        return scanned
    }

    /// The four hex digits at `index` as a UTF-16 code unit, or nil.
    private static func hex4(_ bytes: [UInt8], at index: Int) -> UInt32? {
        guard index + 3 < bytes.count else { return nil }
        var unit: UInt32 = 0
        for byte in bytes[index...(index + 3)] {
            let digit: UInt8
            switch byte {
            case UInt8(ascii: "0")...UInt8(ascii: "9"): digit = byte - UInt8(ascii: "0")
            case UInt8(ascii: "a")...UInt8(ascii: "f"): digit = byte - UInt8(ascii: "a") + 10
            case UInt8(ascii: "A")...UInt8(ascii: "F"): digit = byte - UInt8(ascii: "A") + 10
            default: return nil
            }
            unit = unit << 4 | UInt32(digit)
        }
        return unit
    }
}
