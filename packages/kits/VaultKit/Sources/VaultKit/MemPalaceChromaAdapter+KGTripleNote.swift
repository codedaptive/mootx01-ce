// `triples` (one NoteIR per row, kind `"kg_triple"`, placed under
// `knowledge_graph/triples`):
//
// | column           | NoteIR home                                          |
// |------------------|-------------------------------------------------------|
// | id               | `stableSourceKey` (raw)                               |
// | subject          | `facts[0].subject` (+ rendered into `body`)           |
// | predicate        | `facts[0].predicate` (+ `body`)                       |
// | object           | `facts[0].object` (+ `body`)                          |
// | valid_from       | `facts[0].validFrom` (verbatim — MemPalace stores     |
// |                  | date-only strings; pass-through, not re-formatted)    |
// | valid_to         | `facts[0].validTo` (verbatim)                         |
// | confidence       | `facts[0].confidence`                                 |
// | source_closet    | `frontmatter["source_closet"]`                        |
// | source_file      | `frontmatter["source_file"]` + `source` (`SourceRef`) |
// | source_drawer_id | `frontmatter["source_drawer_id"]`                     |
// | adapter_name     | `frontmatter["adapter_name"]`                         |
// | extracted_at     | `frontmatter["extracted_at"]` verbatim + `originDate` |

extension MemPalaceChromaAdapter {

    /// Pure mapping of one KG `triples` row → `NoteIR`.
    ///
    /// `confidenceText` is SQLite's text rendering of the REAL column
    /// (see the stringification note in MemPalaceChromaAdapter+ChromaNotes.swift);
    /// it is parsed back to a Double for `FactIR.confidence`, whose wire type is numeric.
    static func kgTripleNote(
        id: String, subject: String, predicate: String, object: String,
        validFrom: String?, validTo: String?, confidenceText: String?,
        sourceCloset: String?, sourceFile: String?, sourceDrawerID: String?,
        adapterName: String?, extractedAt: String?
    ) -> NoteIR {
        var frontmatter: [String: String] = [:]
        if let sourceCloset { frontmatter["source_closet"] = sourceCloset }
        if let sourceFile { frontmatter["source_file"] = sourceFile }
        if let sourceDrawerID { frontmatter["source_drawer_id"] = sourceDrawerID }
        if let adapterName { frontmatter["adapter_name"] = adapterName }
        if let extractedAt { frontmatter["extracted_at"] = extractedAt }

        // validFrom/validTo ride VERBATIM (MemPalace stores date-only
        // strings like "2026-04-27"); re-formatting a partial date would
        // invent precision the source never asserted.
        let fact = FactIR(
            subject: subject,
            predicate: predicate,
            object: object,
            validFrom: validFrom,
            validTo: validTo,
            confidence: confidenceText.flatMap(Double.init)
        )

        return NoteIR(
            stableSourceKey: id,
            // The triple rendered as prose — the drawer content a recall
            // can match on. The structured truth is `facts[0]`.
            body: [Block(kind: "markdown", text: "\(subject) \(predicate) \(object)")],
            frontmatter: frontmatter,
            links: [],
            tags: [],
            originalPath: "knowledge_graph/triples",
            originDate: extractedAt
                .flatMap(Self.canonicalISO8601(fromMemPalace:))
                .map(OccurredAt.init(iso8601:)),
            source: sourceFile.map { SourceRef(path: $0, contentHash: "") },
            mootID: nil,
            facts: [fact],
            pathComponents: ["knowledge_graph", "triples"],
            scope: [:],
            kind: "kg_triple"
        )
    }
}
