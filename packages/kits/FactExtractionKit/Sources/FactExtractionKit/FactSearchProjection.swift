import Foundation

/// Rebuildable retrieval text. It is never presented as an assertion and may
/// be regenerated when the projection version changes.
public enum FactSearchProjection {
    public static let version = "kgfact-search-v1"

    public static func build(
        subject: String, predicate: String, object: String, aliases: [String]
    ) -> String {
        var seen = Set<String>()
        return ([subject, predicate, object] + aliases).compactMap { part in
            let normalized = part.split(whereSeparator: { $0.isWhitespace }).joined(separator: " ")
            guard !normalized.isEmpty else { return nil }
            let key = normalized.lowercased()
            return seen.insert(key).inserted ? normalized : nil
        }.joined(separator: " ")
    }
}
