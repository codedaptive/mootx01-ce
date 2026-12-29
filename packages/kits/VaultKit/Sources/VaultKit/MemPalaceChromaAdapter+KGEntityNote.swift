// ### Store 3 — knowledge_graph.sqlite3
//
// `entities` (one NoteIR per row, kind `"kg_entity"`, placed under
// `knowledge_graph/entities`):
//
// | column      | NoteIR home                                        |
// |-------------|-----------------------------------------------------|
// | id          | `stableSourceKey` (raw)                             |
// | name        | `body` (falls back to `id` when empty, I-5) +       |
// |             | `frontmatter["name"]`                               |
// | type        | `frontmatter["type"]`                               |
// | properties  | `frontmatter["properties"]` (the JSON text verbatim)|
// | created_at  | `frontmatter["created_at"]` verbatim + `originDate` |

extension MemPalaceChromaAdapter {

    /// Pure mapping of one KG `entities` row → `NoteIR`.
    static func kgEntityNote(
        id: String, name: String, type: String?,
        properties: String?, createdAt: String?
    ) -> NoteIR {
        var frontmatter: [String: String] = ["name": name]
        if let type { frontmatter["type"] = type }
        if let properties { frontmatter["properties"] = properties }
        if let createdAt { frontmatter["created_at"] = createdAt }

        return NoteIR(
            stableSourceKey: id,
            // I-5: `name` is NOT NULL in the schema but "" is storable;
            // the id is the fallback. An empty or NULL id (read as "") is
            // refused and counted by the import, never written.
            body: [Block(kind: "markdown", text: name.isEmpty ? id : name)],
            frontmatter: frontmatter,
            links: [],
            tags: [],
            originalPath: "knowledge_graph/entities",
            originDate: createdAt
                .flatMap(Self.canonicalISO8601(fromMemPalace:))
                .map(OccurredAt.init(iso8601:)),
            source: nil,
            mootID: nil,
            facts: [],
            pathComponents: ["knowledge_graph", "entities"],
            scope: [:],
            kind: "kg_entity"
        )
    }
}
