import Foundation
import GeniusLocusKit
import LocusKit

// DrawerMapping.slug, the deterministic filename slug derived from drawer content.
extension DrawerMapping {

    // MARK: - Slug derivation

    /// Derive a deterministic human-readable slug from a drawer's content.
    ///
    /// Algorithm:
    /// 1. If the content contains a Markdown `# Heading`, use the heading text.
    /// 2. Otherwise use the first non-empty line.
    /// 3. Sanitize: lowercase, replace non-alphanumeric runs with `-`,
    ///    trim leading/trailing hyphens, truncate to 60 chars.
    /// 4. If the result is empty after sanitization, use a fallback derived
    ///    from the first 8 chars of the lineage UUID.
    ///
    /// The `id` parameter is used as the suffix source when the caller needs
    /// to disambiguate collisions within an export set (the caller is
    /// responsible for detecting and applying the suffix — this function
    /// returns the base slug only).
    static func slug(from content: String, id: UUID) -> String {
        let lines = content.split(
            separator: "\n",
            omittingEmptySubsequences: true
        ).map { String($0) }

        var source = ""
        for line in lines {
            let trimmed = line.trimmingCharacters(in: .whitespaces)
            if trimmed.hasPrefix("#") {
                let stripped = trimmed.drop(while: { $0 == "#" || $0 == " " })
                if !stripped.isEmpty {
                    source = String(stripped)
                    break
                }
            } else if source.isEmpty, !trimmed.isEmpty {
                source = trimmed
            }
        }

        let sanitized = sanitizeSlug(source)

        if sanitized.isEmpty {
            // No usable text — fall back to a short UUID-derived suffix so the
            // slug is always non-empty and collision-free within the estate.
            return "note-" + id.uuidString.prefix(8).lowercased()
        }
        return sanitized
    }

    /// Sanitize a raw string into a filesystem-safe slug.
    ///
    /// - Lowercases the string.
    /// - Replaces any run of characters that are not `[a-z0-9-]` with a single
    ///   `-` (spaces, punctuation, etc. all collapse to one hyphen).
    /// - Trims leading and trailing hyphens.
    /// - Truncates to 60 characters.
    private static func sanitizeSlug(_ s: String) -> String {
        guard !s.isEmpty else { return "" }
        var result = s.lowercased()
        var out = ""
        var lastWasHyphen = false
        for ch in result {
            if ch.isLetter || ch.isNumber {
                out.append(ch)
                lastWasHyphen = false
            } else {
                if !lastWasHyphen { out.append("-") }
                lastWasHyphen = true
            }
        }
        result = out
        result = result.trimmingCharacters(in: CharacterSet(charactersIn: "-"))
        if result.count > 60 {
            result = String(result.prefix(60)).trimmingCharacters(
                in: CharacterSet(charactersIn: "-"))
        }
        return result
    }
}
