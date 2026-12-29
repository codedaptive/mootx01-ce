import Foundation

/// Decodes the key argument to its 32 raw bytes. The argument must be exactly 64 bytes of ASCII hex
/// digits, either case. It is read as UTF-8 bytes, so a multi-byte character cannot count as two
/// digits. Returns nil for anything else, with no panic and no echo of the argument.
func decodeKey(_ text: String) -> Data? {
    let digits = Array(text.utf8)
    // 64 digits are 32 bytes. The length is checked before any digit is read, so a short or long
    // key is refused on its size alone.
    guard digits.count == 64 else { return nil }
    var key = Data(capacity: 32)
    for index in stride(from: 0, to: digits.count, by: 2) {
        guard let high = hexValue(digits[index]), let low = hexValue(digits[index + 1]) else {
            return nil
        }
        key.append((high << 4) | low)
    }
    return key
}

/// The value of one ASCII hex digit, or nil for any other byte. A byte at or above 0x80 is never a
/// digit, so the bytes of a multi-byte character are refused.
private func hexValue(_ byte: UInt8) -> UInt8? {
    switch byte {
    case UInt8(ascii: "0")...UInt8(ascii: "9"): return byte - UInt8(ascii: "0")
    case UInt8(ascii: "a")...UInt8(ascii: "f"): return byte - UInt8(ascii: "a") + 10
    case UInt8(ascii: "A")...UInt8(ascii: "F"): return byte - UInt8(ascii: "A") + 10
    default: return nil
    }
}
