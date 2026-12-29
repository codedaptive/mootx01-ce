import FactExtractionKit
import Foundation

extension NativeFactEvidence {
    static func safeBody(_ body: String) -> Bool {
        !body.contains("\"") && !body.contains("“") && !body.contains("”") &&
        !words(body).contains(where: { ["false", "untrue", "rumor", "rumour", "joke", "joking", "denied", "claimed", "reported", "alleged", "supposedly"].contains($0) })
    }

    static func words(_ text: String) -> [String] {
        text.lowercased().split(whereSeparator: { !$0.isLetter }).map(String.init)
    }
    static func hasScopeMarker(_ text: String) -> Bool {
        let markers: Set<String> = ["if", "unless", "maybe", "perhaps", "probably", "apparently", "reportedly",
            "might", "could", "would", "should", "fictional", "hypothetical", "imagine", "pretend", "suppose"]
        return !Set(words(text)).isDisjoint(with: markers)
    }
    static func name(_ value: String) -> Bool {
        let parts = value.split(separator: " ", omittingEmptySubsequences: false)
        let unresolved: Set<String> = ["he", "she", "they", "we", "you", "it", "his", "her", "their", "our", "your", "someone", "somebody", "anyone", "anybody", "everyone", "everybody", "nobody", "none"]
        return !parts.isEmpty && Set(words(value)).isDisjoint(with: unresolved) && !hasScopeMarker(value) && parts.allSatisfy {
            guard let first = $0.first, first.isUppercase else { return false }
            return $0.allSatisfy { $0.isLetter || $0 == "-" || $0 == "'" || $0 == "’" }
        }
    }
}
