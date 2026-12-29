import Foundation

extension FactGroundingValidator {
    static func normalized(_ value: String) -> String {
        value.split(whereSeparator: { $0.isWhitespace }).joined(separator: " ")
    }

    static func normalizedAliases(_ aliases: [String]) -> [String] {
        var seen = Set<String>()
        var result: [String] = []
        for alias in aliases {
            let value = normalized(alias)
            guard !value.isEmpty, value.unicodeScalars.count <= maximumFieldCharacters else { continue }
            let key = value.lowercased()
            guard seen.insert(key).inserted else { continue }
            result.append(value)
            if result.count == maximumAliasCount { break }
        }
        return result
    }

    static func scalarOccurrences(
        of needle: [Unicode.Scalar], in haystack: [Unicode.Scalar]
    ) -> [(start: Int, end: Int)] {
        guard !needle.isEmpty, needle.count <= haystack.count else { return [] }
        var result: [(start: Int, end: Int)] = []
        for start in 0...(haystack.count - needle.count) {
            if haystack[start..<(start + needle.count)].elementsEqual(needle) {
                result.append((start, start + needle.count))
            }
        }
        return result
    }

    /// The one token definition both ports share (Rust `grounding_tokens`;
    /// shared fixture `Tests/Conformance/grounding_tokens_v1.json`), so the
    /// local extraction gate and the attribution proof agree.
    static func groundingTokens(_ value: String) -> Set<[UInt8]> {
        SourceAttributionProof.groundingTokens(value)
    }
}
