import Foundation

// WikiLink, a parsed Obsidian-style wikilink.
// MARK: - WikiLink

/// A parsed Obsidian-style wikilink.
///
/// Obsidian writes links as `[[Target]]` or `[[Target|Alias]]`. The
/// `raw` field preserves the exact text between the brackets so a
/// re-render is byte-faithful; `target` and `alias` are the parsed
/// view used by `DrawerMapping` to build `.references` tunnels.
public struct WikiLink: Codable, Sendable, Equatable {

    /// The link target — the note name to the left of any pipe.
    public var target: String

    /// The display alias to the right of a `|`, or nil when the link
    /// is a bare `[[Target]]`.
    public var alias: String?

    /// The exact text between the `[[` and `]]`, preserved verbatim so
    /// emission round-trips. This is the string carried into a tunnel's
    /// `label` on import.
    public var raw: String

    public init(target: String, alias: String? = nil, raw: String) {
        self.target = target
        self.alias = alias
        self.raw = raw
    }
}
