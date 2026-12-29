import Foundation

extension ObsidianAdapter {
    /// Extract inline `#tag` tokens from a body, excluding the `# heading`
    /// form (a `#` followed by whitespace). A tag starts with a letter
    /// and continues with word characters, `-`, `_`, or `/`. The `#` must
    /// not be preceded by a word character (so `C#` is not a tag).
    static func parseTags(in body: String) -> [String] {
        let pattern = "(?<![\\w])#([A-Za-z][\\w/-]*)"
        guard let regex = try? NSRegularExpression(pattern: pattern) else { return [] }
        let ns = body as NSString
        let matches = regex.matches(in: body, range: NSRange(location: 0, length: ns.length))
        var tags: [String] = []
        var seen: Set<String> = []
        for match in matches where match.numberOfRanges >= 2 {
            let tag = ns.substring(with: match.range(at: 1))
            // Preserve first-seen order, drop duplicates.
            if seen.insert(tag).inserted {
                tags.append(tag)
            }
        }
        return tags
    }
}
