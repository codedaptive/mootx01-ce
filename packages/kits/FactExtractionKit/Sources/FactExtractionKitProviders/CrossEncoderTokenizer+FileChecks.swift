import Foundation

extension CrossEncoderTokenizer {
    /// The added tokens as content → id: every one special, matched on the
    /// raw text (not normalized, no strip, not single-word), each id inside
    /// Int32 and used once.
    static func addedTokens(_ tokens: [File.Added]) throws -> [String: Int32] {
        var byContent: [String: Int32] = [:]
        var ids: Set<Int32> = []
        for token in tokens {
            guard token.special, !token.normalized, !token.lstrip, !token.rstrip, !token.single_word, !token.content.isEmpty,
                  let id = Int32(exactly: token.id), id >= 0, ids.insert(id).inserted,
                  byContent.updateValue(id, forKey: token.content) == nil else {
                throw invalid
            }
        }
        return byContent
    }

    /// Two `JSONSerialization` values equal key for key and item for item,
    /// with a JSON bool never equal to a number: NSNumber's own equality
    /// takes `true` for `1`, which Rust's JSON comparison does not.
    static func sameJSON(_ lhs: Any?, _ rhs: Any?) -> Bool {
        switch (lhs, rhs) {
        case let (a as NSDictionary, b as NSDictionary):
            // Equal counts and every key of `a` found in `b` with an equal value: the same key set.
            return a.count == b.count && a.allKeys.allSatisfy { sameJSON(a[$0], b[$0]) }
        case let (a as NSArray, b as NSArray):
            return a.count == b.count && zip(a, b).allSatisfy { sameJSON($0, $1) }
        case let (a as String, b as String):
            return a == b
        case let (a as NSNumber, b as NSNumber):
            let isBool = { (n: NSNumber) in CFGetTypeID(n) == CFBooleanGetTypeID() }
            return isBool(a) == isBool(b) && a == b
        default:
            return false
        }
    }

    /// The special's one id, inside 0...Int32.max, else nil.
    static func singleID(_ special: File.Template.Special?) -> Int32? {
        guard let ids = special?.ids, ids.count == 1, let id = Int32(exactly: ids[0]), id >= 0 else { return nil }
        return id
    }
}
