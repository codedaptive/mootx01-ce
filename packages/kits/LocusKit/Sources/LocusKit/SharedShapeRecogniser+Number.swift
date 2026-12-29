import Foundation
import CryptoKit
import PersistenceKit
import SubstrateTypes

extension SharedShapeRecogniser {
    /// A number, by the RFC 8259 grammar, with the shared numeric rules.
    mutating func number(key: String?) -> Bool {
        let start = index
        func digits() -> Int {
            let from = index
            while let byte = peek, (0x30...0x39).contains(byte) { index += 1 }
            return index - from
        }
        if peek == UInt8(ascii: "-") { index += 1 }
        guard let first = peek else { return false }
        if first == UInt8(ascii: "0") { index += 1 } else if (0x31...0x39).contains(first) { _ = digits() } else { return false }
        var integer = true
        if peek == UInt8(ascii: ".") { index += 1; integer = false; guard digits() > 0 else { return false } }
        if peek == UInt8(ascii: "e") || peek == UInt8(ascii: "E") {
            index += 1; integer = false
            if peek == UInt8(ascii: "+") || peek == UInt8(ascii: "-") { index += 1 }
            guard digits() > 0 else { return false }
        }
        // A bounded token, parsed only when short: the token is capped at
        // `maximumNumberBytes` (1024) on both ports. `Double(String)` refuses text
        // over 16,384 bytes and Rust's parser has no such limit, so the shared cap
        // keeps both ports accepting the same numbers and bounds parse cost.
        guard index - start <= FactCanonicalValueStore.maximumNumberBytes else { return false }
        let token = String(decoding: bytes[start..<index], as: UTF8.self)
        guard let value = Double(token), value.isFinite,
              value.magnitude <= FactCanonicalValueStore.maximumNumberMagnitude else { return false }
        let parts = token.split(whereSeparator: { $0 == "e" || $0 == "E" })
        let mantissa = parts.first ?? ""
        // Foundation and serde disagree near the largest double and on a zero
        // with an exponent where they decode the number, so both are refused
        // everywhere.
        if value == 0, mantissa.contains(where: { ("1"..."9").contains($0) }) || parts.count > 1 || token.hasPrefix("-") {
            return false
        }
        if let key, FactCanonicalValueStore.integerKeys.contains(key), !integer || Int64(token) == nil { return false }
        return true
    }
}
