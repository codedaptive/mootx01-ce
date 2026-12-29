import Foundation
import CryptoKit
import PersistenceKit
import SubstrateTypes

/// The RFC 8259 recogniser behind `FactCanonicalValueStore.hasSharedShape`.
struct SharedShapeRecogniser {
    let bytes: [UInt8]
    var index = 0

    init(bytes: [UInt8]) { self.bytes = bytes }

    var peek: UInt8? { index < bytes.count ? bytes[index] : nil }

    mutating func whitespace() {
        while let byte = peek, byte == 0x20 || byte == 0x09 || byte == 0x0A || byte == 0x0D { index += 1 }
    }

    mutating func literal(_ word: String) -> Bool {
        let expected = Array(word.utf8)
        guard bytes.count - index >= expected.count, Array(bytes[index..<index + expected.count]) == expected else { return false }
        index += expected.count
        return true
    }

    /// One value at `depth` (an object or array opened here is at `depth`);
    /// `key` is the member key it belongs to, if any.
    mutating func value(depth: Int, key: String?) -> Bool {
        guard let byte = peek else { return false }
        switch byte {
        case UInt8(ascii: "{"): return object(depth: depth)
        case UInt8(ascii: "["): return array(depth: depth)
        case UInt8(ascii: "\""): return string() != nil
        case UInt8(ascii: "t"): return literal("true")
        case UInt8(ascii: "f"): return literal("false")
        case UInt8(ascii: "n"): return literal("null")
        case UInt8(ascii: "-"), UInt8(ascii: "0")...UInt8(ascii: "9"): return number(key: key)
        default: return false
        }
    }

    mutating func object(depth: Int) -> Bool {
        guard depth <= FactCanonicalValueStore.maximumPayloadNesting else { return false }
        index += 1
        whitespace()
        var keys: Set<[UInt8]> = []
        if peek == UInt8(ascii: "}") { index += 1; return true }
        while true {
            guard peek == UInt8(ascii: "\""), let key = string(), key.allSatisfy({ $0 < 0x80 }),
                  keys.insert(key).inserted else { return false }
            whitespace()
            guard peek == UInt8(ascii: ":") else { return false }
            index += 1
            whitespace()
            guard value(depth: depth + 1, key: String(decoding: key, as: UTF8.self)) else { return false }
            whitespace()
            switch peek {
            case UInt8(ascii: ",")?: index += 1; whitespace()
            case UInt8(ascii: "}")?: index += 1; return true
            default: return false
            }
        }
    }

    mutating func array(depth: Int) -> Bool {
        guard depth <= FactCanonicalValueStore.maximumPayloadNesting else { return false }
        index += 1
        whitespace()
        if peek == UInt8(ascii: "]") { index += 1; return true }
        while true {
            guard value(depth: depth + 1, key: nil) else { return false }
            whitespace()
            switch peek {
            case UInt8(ascii: ",")?: index += 1; whitespace()
            case UInt8(ascii: "]")?: index += 1; return true
            default: return false
            }
        }
    }
}
