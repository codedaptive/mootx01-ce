// ### Store 1 — chroma.sqlite3 (one NoteIR per embedding row)
//
// | MemPalace field            | NoteIR home                                            |
// |----------------------------|--------------------------------------------------------|
// | embedding_id               | `stableSourceKey` (raw, un-namespaced)                 |
// | chroma:document            | `body` (single `"markdown"` block)                     |
// | wing                       | `frontmatter["wing"]` + `pathComponents[0]`            |
// | hall                       | `frontmatter["hall"]` + `pathComponents` (when present)|
// | room                       | `frontmatter["room"]` + `pathComponents` last          |
// | wing/hall/room joined "/"  | `originalPath`                                         |
// | filed_at                   | `frontmatter["filed_at"]` verbatim + `originDate`      |
// |                            | (normalized, see `canonicalISO8601(fromMemPalace:)`)   |
// | date (diary rows)          | `frontmatter["date"]` verbatim (+ `originDate`         |
// |                            | fallback when `filed_at` is absent/unparseable)        |
// | source_file                | `frontmatter["source_file"]` + `source` (`SourceRef`,  |
// |                            | empty `contentHash` — MemPalace records no hash)       |
// | source_mtime (REAL)        | `frontmatter["source_mtime"]` (SQLite text form)       |
// | chunk_index (INT)          | `frontmatter["chunk_index"]`                           |
// | added_by                   | `frontmatter["added_by"]`                              |
// | agent (diary rows)         | `frontmatter["agent"]`                                 |
// | topic (diary rows)         | `frontmatter["topic"]`                                 |
// | type (diary rows)          | `frontmatter["type"]`; drives `kind`                   |
// | drawer_count (closets)     | `frontmatter["drawer_count"]`                          |
// | normalize_version (INT)    | `frontmatter["normalize_version"]`                     |
// | entities ("A;B;C")         | `frontmatter["entities"]` verbatim + one `FactIR`      |
// |                            | per entity: (entity, "mentioned_in", embedding_id)     |
// | any other metadata key     | `frontmatter[key]` verbatim (future-proof: unknown     |
// |                            | keys ride through, never dropped)                      |
// | collection membership      | `kind`: `"closet_summary"` for the closets             |
// |                            | collection; `"diary_entry"` when `type=diary_entry`;   |
// |                            | `"drawer"` otherwise                                   |

extension MemPalaceChromaAdapter {

    /// Pure mapping of one chroma row → `NoteIR`. See the file header
    /// for the complete field table.
    static func chromaNote(id: String, metadata: [String: String], isCloset: Bool) -> NoteIR {
        // Frontmatter: every metadata key VERBATIM (no prefix), except the
        // document text, whose home is the body.
        var frontmatter = metadata
        let document = frontmatter.removeValue(forKey: "chroma:document") ?? ""

        // Placement: wing / hall / room in palace order. `hall` is present
        // on most drawer rows and absent on closets; only present, non-empty
        // components ride.
        let pathComponents = ["wing", "hall", "room"].compactMap { key -> String? in
            guard let v = metadata[key], !v.isEmpty else { return nil }
            return v
        }

        // kind: collection membership first (a closet summary is a closet
        // summary even if it ever grew a `type` key), then the diary
        // discriminator, then the plain-drawer default.
        let kind: String
        if isCloset {
            kind = "closet_summary"
        } else if metadata["type"] == "diary_entry" {
            kind = "diary_entry"
        } else {
            kind = "drawer"
        }

        // Origin date: `filed_at` (full timestamp, every row) wins; the
        // diary `date` key (date-only) is the fallback. The verbatim
        // strings stay in frontmatter either way — normalization here is
        // additive, never destructive.
        let originDate = (metadata["filed_at"].flatMap(Self.canonicalISO8601(fromMemPalace:))
            ?? metadata["date"].flatMap(Self.canonicalISO8601(fromMemPalace:)))
            .map(OccurredAt.init(iso8601:))

        // entities: semicolon-separated entity names (MemPalace miner
        // format "A;B;C") → one mention fact per entity. The object is
        // this row's stable key so the mention is anchored to its note.
        let facts: [FactIR] = (metadata["entities"] ?? "")
            .split(separator: ";")
            .map(String.init)
            .filter { !$0.isEmpty }
            .map { FactIR(subject: $0, predicate: "mentioned_in", object: id) }

        // source_file → SourceRef. MemPalace records no content hash, so
        // contentHash is empty (the SourceRef contract allows an
        // adapter-defined format; "no hash recorded" is the honest value).
        let source = metadata["source_file"].map {
            SourceRef(path: $0, contentHash: "")
        }

        return NoteIR(
            stableSourceKey: id,
            body: [Block(kind: "markdown", text: document)],
            frontmatter: frontmatter,
            links: [],
            tags: [],
            originalPath: pathComponents.joined(separator: "/"),
            originDate: originDate,
            source: source,
            mootID: nil,
            facts: facts,
            pathComponents: pathComponents,
            scope: [:],
            kind: kind
        )
    }
}
