import Foundation

// MemPalaceChromaAdapter.knowledgeGraphNotes — reads `knowledge_graph.sqlite3` into notes.

extension MemPalaceChromaAdapter {

    /// Read the KG file into one note per entity and one per triple. A
    /// missing file is an empty KG (a palace whose KG was never built).
    /// The file's size on disk is NOT charged: only the column text this
    /// adapter actually materializes is, row by row, inside `query`. A
    /// large SQLite file whose rows are never read costs no memory.
    /// A NULL id is read as "" and the row is still mapped; the import
    /// (`VaultBridge.importNotes`) refuses a KG note whose `stableSourceKey`
    /// is empty and counts it in `itemsSkipped`.
    static func knowledgeGraphNotes(
        dbPath: String, budget: MemPalaceImportBudget
    ) throws -> [NoteIR] {
        guard FileManager.default.fileExists(atPath: dbPath) else { return [] }
        let db = try SQLiteReadOnly(path: dbPath, budget: budget)
        var notes: [NoteIR] = []

        for row in try db.query(
            "SELECT id, name, type, properties, created_at FROM entities ORDER BY id",
            context: "entities scan"
        ) {
            notes.append(Self.kgEntityNote(
                id: row[0] ?? "", name: row[1] ?? "", type: row[2],
                properties: row[3], createdAt: row[4]))
        }

        for row in try db.query(
            """
            SELECT id, subject, predicate, object, valid_from, valid_to,
                   CAST(confidence AS TEXT), source_closet, source_file,
                   source_drawer_id, adapter_name, extracted_at
            FROM triples ORDER BY id
            """,
            context: "triples scan"
        ) {
            notes.append(Self.kgTripleNote(
                id: row[0] ?? "", subject: row[1] ?? "", predicate: row[2] ?? "",
                object: row[3] ?? "", validFrom: row[4], validTo: row[5],
                confidenceText: row[6], sourceCloset: row[7], sourceFile: row[8],
                sourceDrawerID: row[9], adapterName: row[10], extractedAt: row[11]))
        }
        return notes
    }
}
