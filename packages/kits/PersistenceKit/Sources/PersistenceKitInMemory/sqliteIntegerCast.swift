import Foundation
import PersistenceKit
import SubstrateTypes

func sqliteIntegerCast(_ value: TypedValue) -> Int64? {
    switch value {
    case .null: return nil
    case .int(let i), .bitmap(let i): return i
    case .bool(let b): return b ? 1 : 0
    case .hlc(let hlc): return Int64(bitPattern: hlc.packed)
    case .float(let real): return saturatingTruncation(real)
    case .text(let text): return leadingInteger(text.utf8)
    case .blob(let bytes), .json(let bytes): return leadingInteger(bytes)
    case .fingerprint(let fp): return leadingInteger(fp.wireBytes)
    case .uuid(let uuid): return leadingInteger(uuid.uuidString.utf8)
    case .timestamp(let date): return leadingInteger(ISO8601.string(from: date).utf8)
    case .array: return 0
    }
}

private func saturatingTruncation(_ real: Double) -> Int64? {
    if real.isNaN { return nil }
    if real >= 9_223_372_036_854_775_808.0 { return .max }
    if real < -9_223_372_036_854_775_808.0 { return .min }
    return Int64(real)
}

private func leadingInteger<Bytes: Sequence>(_ bytes: Bytes) -> Int64 where Bytes.Element == UInt8 {
    var iterator = bytes.makeIterator()
    var byte = iterator.next()
    while let b = byte, b == 0x20 || (0x09...0x0D).contains(b) { byte = iterator.next() }
    var negative = false
    if let b = byte, b == UInt8(ascii: "-") || b == UInt8(ascii: "+") {
        negative = b == UInt8(ascii: "-")
        byte = iterator.next()
    }
    let limit: UInt64 = negative ? 9_223_372_036_854_775_808 : 9_223_372_036_854_775_807
    var magnitude: UInt64 = 0
    while let b = byte, (UInt8(ascii: "0")...UInt8(ascii: "9")).contains(b) {
        let digit = UInt64(b - UInt8(ascii: "0"))
        magnitude = magnitude > (limit - digit) / 10 ? limit : magnitude * 10 + digit
        byte = iterator.next()
    }
    return negative ? Int64(bitPattern: 0 &- magnitude) : Int64(magnitude)
}
