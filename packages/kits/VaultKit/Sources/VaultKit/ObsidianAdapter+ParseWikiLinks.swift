import Foundation

extension ObsidianAdapter {
    /// Extract wikilinks `[[Target]]` / `[[Target|Alias]]` from a body.
    static func parseWikiLinks(in body: String) -> [WikiLink] {
        // `[[` then any chars that are not `]`, then `]]`. Non-greedy on
        // the inner run via the negated class.
        let pattern = "\\[\\[([^\\]]+)\\]\\]"
        guard let regex = try? NSRegularExpression(pattern: pattern) else { return [] }
        let ns = body as NSString
        let matches = regex.matches(in: body, range: NSRange(location: 0, length: ns.length))
        var links: [WikiLink] = []
        for match in matches where match.numberOfRanges >= 2 {
            let inner = ns.substring(with: match.range(at: 1))
            if let pipe = inner.firstIndex(of: "|") {
                let target = String(inner[inner.startIndex..<pipe])
                let alias = String(inner[inner.index(after: pipe)...])
                links.append(WikiLink(target: target, alias: alias, raw: inner))
            } else {
                links.append(WikiLink(target: inner, alias: nil, raw: inner))
            }
        }
        return links
    }
}
