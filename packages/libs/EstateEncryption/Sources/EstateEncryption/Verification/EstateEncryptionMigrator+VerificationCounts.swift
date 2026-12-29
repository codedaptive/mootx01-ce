import SQLCipher

extension EstateEncryptionMigrator {
    /// TOTAL row counts (including tombstoned rows) of the four gated
    /// tables. Totals, not active-only: the physical clone must preserve
    /// every row, tombstoned included, so the strictest comparable number
    /// is the right gate.
    ///
    /// Table names are the substrate schema's (LocusKitSchema.swift):
    /// `drawers`, `kg_facts`, `tunnels`, `recall_trace`.
    public static func verificationCounts(atPath path: String, keyHex: String? = nil) throws -> VerificationCounts {
        let db = try openRaw(path: path, keyHex: keyHex)
        defer { sqlite3_close_v2(db) }
        return VerificationCounts(
            drawers: try countRows(db, table: "drawers"),
            kgFacts: try countRows(db, table: "kg_facts"),
            tunnels: try countRows(db, table: "tunnels"),
            recallTraces: try countRows(db, table: "recall_trace"))
    }
}
