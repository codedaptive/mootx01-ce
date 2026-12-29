// ## Numeric metadata stringification
//
// `int_value` / `float_value` / `bool_value` are converted to text BY
// SQLITE ITSELF (`CAST(... AS TEXT)` in the query), not by host-language
// float formatting. SQLite's shortest-round-trip float rendering is one
// shared implementation, so REAL values such as `source_mtime` come out
// identical in every port. Host formatting can disagree on edge cases
// (e.g. integral floats: "1.0" vs "1").

extension MemPalaceChromaAdapter {

    /// Read both collections from the ChromaDB file into notes.
    func chromaNotes(dbPath: String, budget: MemPalaceImportBudget) throws -> [NoteIR] {
        let db = try SQLiteReadOnly(path: dbPath, budget: budget)
        var notes: [NoteIR] = []
        for (collection, isCloset) in [(drawersCollection, false), (closetsCollection, true)] {
            // A palace may legitimately lack a collection (e.g. closets
            // never built); absence yields zero notes from it, not an error.
            guard let segmentID = try Self.metadataSegmentID(db: db, collection: collection)
            else { continue }
            for (embeddingID, metadata) in try Self.metadataRows(db: db, segmentID: segmentID) {
                notes.append(Self.chromaNote(
                    id: embeddingID, metadata: metadata, isCloset: isCloset))
            }
        }
        return notes
    }

    /// The METADATA segment id for a collection name, or nil when the
    /// collection does not exist in this file. ChromaDB stores per-row
    /// metadata under the collection's metadata segment, so this id is the
    /// join key for everything we read.
    static func metadataSegmentID(db: SQLiteReadOnly, collection: String) throws -> String? {
        let rows = try db.query(
            """
            SELECT s.id FROM segments s
            JOIN collections c ON s.collection = c.id
            WHERE c.name = ?1 AND s.scope = 'METADATA'
            LIMIT 1
            """,
            bindings: [collection],
            context: "segment lookup"
        )
        return rows.first?.first ?? nil
    }

    /// All metadata rows of one segment, grouped per embedding:
    /// `[(embeddingID, [key: textValue])]` in embedding-rowid order.
    ///
    /// The value is COALESCEd across the four typed columns with the
    /// numeric ones CAST to text by SQLite itself — see the file header
    /// for why that (and not host-language float formatting) is the
    /// cross-port determinism anchor.
    ///
    /// Rows are consumed through `forEachRow` and grouped as they arrive, so
    /// this scan is materialized ONCE. It is the adapter's largest: 447,955
    /// rows and 34,157,687 value-bytes on the measured real palace. Reading it
    /// into an intermediate `[[String?]]` and regrouping afterwards would hold
    /// two full copies at peak.
    static func metadataRows(
        db: SQLiteReadOnly, segmentID: String
    ) throws -> [(id: String, metadata: [String: String])] {
        var out: [(id: String, metadata: [String: String])] = []
        var currentID: String?
        var currentMeta: [String: String] = [:]
        try db.forEachRow(
            """
            SELECT e.embedding_id, m.key,
                   COALESCE(m.string_value,
                            CAST(m.int_value AS TEXT),
                            CAST(m.float_value AS TEXT),
                            CAST(m.bool_value AS TEXT))
            FROM embeddings e
            JOIN embedding_metadata m ON m.id = e.id
            WHERE e.segment_id = ?1
            ORDER BY e.id, m.key
            """,
            bindings: [segmentID],
            context: "metadata scan"
        ) { row in
            guard let id = row[0], let key = row[1] else { return }
            if id != currentID {
                if let finished = currentID { out.append((finished, currentMeta)) }
                currentID = id
                currentMeta = [:]
            }
            // A row whose four value columns are all NULL has no value to
            // carry; the key is skipped (ChromaDB never writes such rows).
            if let value = row[2] { currentMeta[key] = value }
        }
        if let finished = currentID { out.append((finished, currentMeta)) }
        return out
    }
}
