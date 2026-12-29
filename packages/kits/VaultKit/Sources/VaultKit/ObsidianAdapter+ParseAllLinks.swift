import Foundation

extension ObsidianAdapter {
    /// Parse BOTH wikilinks `[[Target]]` / `[[Target|Alias]]` AND standard
    /// markdown links `[text](path.md)` from a body, returning a unified
    /// `[WikiLink]` with duplicates removed.
    ///
    /// Standard-md links use: `target = path basename without .md`,
    /// `alias = link text`, `raw = preserved inner text` so emission
    /// can reconstruct them. This lets vaults written in OKF mode
    /// (standard-md links) and vaults written in pure-Obsidian mode
    /// (wikilinks) both round-trip through the same `links` field.
    static func parseAllLinks(in body: String) -> [WikiLink] {
        var links: [WikiLink] = []
        var seenRaw: Set<String> = []

        // 1. Parse wikilinks.
        for link in parseWikiLinks(in: body) {
            if seenRaw.insert(link.raw).inserted {
                links.append(link)
            }
        }

        // 2. Parse standard-md links `[text](url)`.
        for link in parseStandardMDLinks(in: body) {
            if seenRaw.insert(link.raw).inserted {
                links.append(link)
            }
        }

        return links
    }
}
