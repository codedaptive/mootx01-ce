// ConfigJSONText+HasDuplicate.swift — the repeated-key check of the readability rule.

import Foundation

extension ConfigJSONText {

    /// Whether some object in `data` names a key twice, or names a key this scan
    /// cannot decode (refused rather than passed, since its repeats cannot be
    /// compared). Meant for text that also parses as JSON; text that does not is
    /// the parser's to refuse. Rust: `has_duplicate_keys`.
    static func hasDuplicate(_ data: Data) -> Bool {
        let bytes = [UInt8](data)
        // Per open container: nil for an array, else the object's keys so far.
        var stack: [Set<Data>?] = []
        var expectingKey = false
        var index = 0
        while index < bytes.count {
            switch bytes[index] {
            case UInt8(ascii: "{"): stack.append([]); expectingKey = true
            case UInt8(ascii: "["): stack.append(nil); expectingKey = false
            case UInt8(ascii: "}"), UInt8(ascii: "]"): _ = stack.popLast(); expectingKey = false
            case UInt8(ascii: ","): expectingKey = (stack.last ?? nil) != nil
            case UInt8(ascii: ":"): expectingKey = false
            case UInt8(ascii: "\""):
                let start = index
                index += 1
                // Now past the opening quote; scan to the closing quote, and a backslash escapes the next byte.
                while index < bytes.count, bytes[index] != UInt8(ascii: "\"") {
                    index += bytes[index] == UInt8(ascii: "\\") ? 2 : 1
                }
                if expectingKey, index < bytes.count, let top = stack.indices.last, stack[top] != nil {
                    // A key that does not decode is a refusal, never "no repeat": a reader must not pass
                    // text whose keys it cannot compare. Rust: the same rule.
                    guard let key = try? JSONSerialization.jsonObject(with: Data(bytes[start...index]),
                                                                      options: .fragmentsAllowed) as? String
                    else { return true }
                    // Inserted through the subscript, so the set grows in place. A copy taken out of the
                    // stack and written back would copy the whole set on every key, quadratic in the key
                    // count on bytes a peer controls.
                    if !stack[top]!.insert(Data(key.utf8)).inserted { return true }
                }
            default: break
            }
            index += 1
        }
        return false
    }
}
