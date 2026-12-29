import Foundation
import CryptoKit
import PersistenceKit
import SubstrateTypes

extension SharedShapeRecogniser {
    /// A string, returned as its unescaped UTF-8 bytes.
    mutating func string() -> [UInt8]? {
        index += 1
        var out: [UInt8] = []
        var pendingHigh: UInt32?
        while let byte = peek {
            if pendingHigh != nil, byte != UInt8(ascii: "\\") { return nil }
            switch byte {
            case UInt8(ascii: "\""):
                index += 1
                return out
            case 0x00...0x1F:
                return nil
            case UInt8(ascii: "\\"):
                guard index + 1 < bytes.count else { return nil }
                let escape = bytes[index + 1]
                index += 2
                if pendingHigh != nil, escape != UInt8(ascii: "u") { return nil }
                switch escape {
                case UInt8(ascii: "\""), UInt8(ascii: "\\"), UInt8(ascii: "/"): out.append(escape)
                case UInt8(ascii: "b"): out.append(0x08)
                case UInt8(ascii: "f"): out.append(0x0C)
                case UInt8(ascii: "n"): out.append(0x0A)
                case UInt8(ascii: "r"): out.append(0x0D)
                case UInt8(ascii: "t"): out.append(0x09)
                case UInt8(ascii: "u"):
                    guard index + 4 <= bytes.count else { return nil }
                    let hex = bytes[index..<index + 4]
                    guard hex.allSatisfy({ (0x30...0x39).contains($0) || (0x41...0x46).contains($0) || (0x61...0x66).contains($0) }),
                          let unit = UInt32(String(decoding: hex, as: UTF8.self), radix: 16) else { return nil }
                    index += 4
                    if let high = pendingHigh {
                        guard (0xDC00...0xDFFF).contains(unit),
                              let scalar = Unicode.Scalar(0x10000 + ((high - 0xD800) << 10) + (unit - 0xDC00)) else { return nil }
                        out.append(contentsOf: Array(String(Character(scalar)).utf8))
                        pendingHigh = nil
                    } else if (0xD800...0xDBFF).contains(unit) {
                        pendingHigh = unit
                    } else if (0xDC00...0xDFFF).contains(unit) {
                        return nil
                    } else {
                        guard let scalar = Unicode.Scalar(unit) else { return nil }
                        out.append(contentsOf: Array(String(Character(scalar)).utf8))
                    }
                default:
                    return nil
                }
            default:
                // The bytes are valid UTF-8; copy them through.
                out.append(byte)
                index += 1
            }
        }
        return nil
    }
}
