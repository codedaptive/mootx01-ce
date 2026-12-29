import PersistenceKit
@testable import PersistenceKitPostgreSQL
import Testing

@Suite("PostgreSQL index collation")
struct PostgreSQLIndexCollationTests {
    private let schema = SchemaDeclaration(kitID: "IndexCollation", version: 1, tables: [
        TableDeclaration(
            name: "items", columns: [.text("label"), .int("number")], primaryKey: ["label"],
            generatedColumns: [
                GeneratedColumn(name: "generated_label", type: .text, expression: .column("label"))
            ])
    ])

    @Test func collatedIndexPutsCollateOnTextKeysOnly() throws {
        let index = IndexDeclaration(name: "idx_items_mixed", table: "items",
            columns: ["label", "number", "generated_label"], collation: .byteOrder)
        #expect(try PostgreSQLSchemaEmitter.createIndexSQL(index, schema: schema)
            == "CREATE INDEX IF NOT EXISTS \"idx_items_mixed\" ON \"items\" (\"label\" COLLATE \"C\", \"number\", \"generated_label\" COLLATE \"C\")")
    }

    @Test func uncollatedIndexDDLIsUnchanged() throws {
        let index = IndexDeclaration(name: "idx_items_mixed", table: "items",
            columns: ["label", "number", "generated_label"])
        #expect(try PostgreSQLSchemaEmitter.createIndexSQL(index, schema: schema)
            == "CREATE INDEX IF NOT EXISTS \"idx_items_mixed\" ON \"items\" (\"label\", \"number\", \"generated_label\")")
    }

    @Test func collatedIndexWithNoTextKeyIsUnchanged() throws {
        let index = IndexDeclaration(name: "idx_items_number", table: "items",
            columns: ["number"], collation: .byteOrder)
        #expect(try PostgreSQLSchemaEmitter.createIndexSQL(index, schema: schema)
            == "CREATE INDEX IF NOT EXISTS \"idx_items_number\" ON \"items\" (\"number\")")
    }

    @Test func collatedIndexOnUndeclaredTableIsUnchanged() throws {
        let index = IndexDeclaration(name: "idx_other_label", table: "other",
            columns: ["label"], collation: .byteOrder)
        #expect(try PostgreSQLSchemaEmitter.createIndexSQL(index, schema: schema)
            == "CREATE INDEX IF NOT EXISTS \"idx_other_label\" ON \"other\" (\"label\")")
    }

    @Test func collatedPartialUniqueIndexKeepsWhereUncollated() throws {
        let index = IndexDeclaration(name: "idx_items_label_live", table: "items", columns: ["label"],
            unique: true, predicate: .eq(Column(table: "items", name: "label"), .text("live")),
            collation: .byteOrder)
        #expect(try PostgreSQLSchemaEmitter.createIndexSQL(index, schema: schema)
            == "CREATE UNIQUE INDEX IF NOT EXISTS \"idx_items_label_live\" ON \"items\" (\"label\" COLLATE \"C\") WHERE \"label\" = 'live'")
    }

    @Test func addIndexOperationCarriesCollation() throws {
        let index = IndexDeclaration(name: "idx_items_mixed", table: "items",
            columns: ["label", "number", "generated_label"], collation: .byteOrder)
        #expect(try PostgreSQLBackend.operationSQL(.addIndex(index), schema: schema)
            == ["CREATE INDEX IF NOT EXISTS \"idx_items_mixed\" ON \"items\" (\"label\" COLLATE \"C\", \"number\", \"generated_label\" COLLATE \"C\")"])
    }
}
