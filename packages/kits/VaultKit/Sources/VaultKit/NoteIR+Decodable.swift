import Foundation

// NoteIR.init(from:), the hand-written decoding that defaults the full-fidelity fields.
extension NoteIR {

    // Decoding is hand-written (encoding stays synthesized) so that JSON without
    // `facts`, `pathComponents`, `scope`, or `kind` keys still decodes to the
    // documented defaults. Those four fields are non-optional, so synthesized
    // decoding would reject such payloads outright.
    enum CodingKeys: String, CodingKey {
        case stableSourceKey, body, frontmatter, links, tags
        case originalPath, originDate, source, mootID
        case facts, pathComponents, scope, kind
    }

    public init(from decoder: Decoder) throws {
        let c = try decoder.container(keyedBy: CodingKeys.self)
        self.stableSourceKey = try c.decode(String.self, forKey: .stableSourceKey)
        self.body = try c.decode([Block].self, forKey: .body)
        self.frontmatter = try c.decode([String: String].self, forKey: .frontmatter)
        self.links = try c.decode([WikiLink].self, forKey: .links)
        self.tags = try c.decode([String].self, forKey: .tags)
        self.originalPath = try c.decode(String.self, forKey: .originalPath)
        self.originDate = try c.decodeIfPresent(OccurredAt.self, forKey: .originDate)
        self.source = try c.decodeIfPresent(SourceRef.self, forKey: .source)
        self.mootID = try c.decodeIfPresent(UUID.self, forKey: .mootID)
        // Full-fidelity fields: absent in pre-extension JSON → defaults.
        self.facts = try c.decodeIfPresent([FactIR].self, forKey: .facts) ?? []
        self.pathComponents = try c.decodeIfPresent([String].self, forKey: .pathComponents) ?? []
        self.scope = try c.decodeIfPresent([String: String].self, forKey: .scope) ?? [:]
        self.kind = try c.decodeIfPresent(String.self, forKey: .kind) ?? "note"
    }
}
