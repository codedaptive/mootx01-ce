import PersistenceKit
@testable import PersistenceKitSQLite
import Testing

struct SQLiteIndexCollationTests {
    @Test func sqliteIndexDDLIgnoresCollation() throws {
        let index = IndexDeclaration(name: "idx_items_mixed", table: "items",
            columns: ["label", "number", "generated_label"], collation: .byteOrder)
        let sql = try SQLiteSchema.createIndex(index)
        #expect(sql == "CREATE INDEX IF NOT EXISTS \"idx_items_mixed\" ON \"items\" (\"label\", \"number\", \"generated_label\")")
        #expect(!sql.contains("COLLATE"))
    }
}
