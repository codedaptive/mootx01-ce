import Foundation

extension ObsidianAdapter {
    /// Extract standard markdown links `[text](path.md)` from a body.
    ///
    /// Only matches local `.md` links (not `http://…` or `#anchor`-only links)
    /// so that external hyperlinks don't pollute the `links` list. Each parsed
    /// link has:
    /// - `target`: the basename of the path without `.md` (e.g. `"Alpha"`)
    /// - `alias`: the link text (e.g. `"My Note"`)
    /// - `raw`: preserved verbatim as `"alias||path"` so round-trip emission
    ///   can reconstruct the correct standard-md form.
    static func parseStandardMDLinks(in body: String) -> [WikiLink] {
        // Pattern: [text](anything.md) where the path does not start with http
        // or a `#` anchor-only reference.
        let pattern = "\\[([^\\]]+)\\]\\(([^)]+\\.md)\\)"
        guard let regex = try? NSRegularExpression(pattern: pattern) else { return [] }
        let ns = body as NSString
        let matches = regex.matches(in: body, range: NSRange(location: 0, length: ns.length))
        var links: [WikiLink] = []
        for match in matches where match.numberOfRanges >= 3 {
            let text = ns.substring(with: match.range(at: 1))
            let path = ns.substring(with: match.range(at: 2))
            // Skip external links.
            if path.hasPrefix("http://") || path.hasPrefix("https://") { continue }
            // Target = basename without .md.
            let basename = (path as NSString).lastPathComponent
            let target = basename.hasSuffix(".md")
                ? String(basename.dropLast(3))
                : basename
            // Raw preserves enough info to reconstruct the link: "text||path"
            // so we can distinguish alias from path on re-emission.
            let raw = "\(text)||\(path)"
            links.append(WikiLink(target: target, alias: text, raw: raw))
        }
        return links
    }
}
