// The fixture index-catalog helpers of SchemaV24IndexDropIntegrationTests: the
// legacy and kept index names, their DDL, and the SQLite/PostgreSQL catalog reads.
import Foundation
import PersistenceKitSQLite
import SQLite3
import Testing

extension SchemaV24IndexDropIntegrationTests {
    private static let oldNames: Set<String> = [
        "idx_drawers_span_debt", "idx_kg_facts_vector_debt", "idx_kg_facts_vector_holders",
    ]
    private static let keptNames: Set<String> = [
        "idx_drawers_span_debt_bytes", "idx_kg_facts_vector_debt_bytes",
        "idx_kg_facts_vector_holders_bytes", "idx_drawers_active_id_bytes",
        "idx_drawers_span_debt_count", "idx_kg_facts_vector_debt_count",
    ]
    // Historical, uncollated declarations. Creating these is fixture setup, not
    // an implementation of the drop hop being tested.
    private static let legacyDefinitions: [(String, String, String)] = [
        ("idx_drawers_span_debt", "drawers", #"("tombstonedAt", "id") WHERE ("tombstonedAt" IS NULL AND "content" != '' AND ("operationalBitmap" & 134217728) = 0)"#),
        ("idx_kg_facts_vector_debt", "kg_facts", #"("id") WHERE ("g_state_cluster" < 16 AND ("operationalBitmap" & 16384) = 0)"#),
        ("idx_kg_facts_vector_holders", "kg_facts", #"("g_state_cluster", "id") WHERE ("g_state_cluster" >= 16 AND ("operationalBitmap" & 16384) = 16384)"#),
    ]
    static let postgresCatalog =
        "SELECT indexname::text FROM pg_indexes WHERE schemaname = 'moot' ORDER BY indexname"

    func legacyDDL(prefix: String) -> [String] {
        Self.legacyDefinitions.map { name, table, suffix in
            "CREATE INDEX \"\(name)\" ON \(prefix)\"\(table)\" \(suffix)"
        }
    }

    /// Errors must throw, not become an empty catalog that would satisfy an
    /// absence assertion. The open goes through the linked-engine admission API.
    func sqliteSQL(_ url: URL, _ sql: String, read: Bool) throws -> [String] {
        var db: OpaquePointer?
        let rc = try SQLiteOpen.sqliteOpenV2(url.path, &db, SQLITE_OPEN_READWRITE, nil)
        defer { sqlite3_close(db) }
        try #require(rc == SQLITE_OK)
        var statement: OpaquePointer?
        try #require(sqlite3_prepare_v2(db, sql, -1, &statement, nil) == SQLITE_OK)
        defer { sqlite3_finalize(statement) }
        var values: [String] = []
        while true {
            let step = sqlite3_step(statement)
            if step == SQLITE_DONE { return values }
            try #require(step == SQLITE_ROW)
            if read {
                let text = try #require(sqlite3_column_text(statement, 0))
                values.append(String(cString: text))
            }
        }
    }

    func sqliteCatalog(_ url: URL) throws -> Set<String> {
        Set(try sqliteSQL(url, "SELECT name FROM sqlite_master WHERE type = 'index' ORDER BY name", read: true))
    }

    func requireBefore(_ names: Set<String>) {
        #expect(Self.oldNames.isSubset(of: names))
        #expect(Self.keptNames.isSubset(of: names))
    }

    func requireAfter(_ names: Set<String>, before: Set<String>? = nil) {
        #expect(names.isDisjoint(with: Self.oldNames))
        #expect(Self.keptNames.isSubset(of: names))
        if let before { #expect(names == before.subtracting(Self.oldNames)) }
    }
}
