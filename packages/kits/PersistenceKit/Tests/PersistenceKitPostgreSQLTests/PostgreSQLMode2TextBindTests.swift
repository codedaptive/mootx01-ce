import Foundation
import Testing
import PersistenceKit
@testable import PersistenceKitPostgreSQL

@Suite("PostgreSQL Mode 2 text bind")
struct PostgreSQLMode2TextBindTests {
    private let config = EstateEncryptionConfig(.rowEncryption)
    private let blob: TypedValue = .blob(Data([0x00, 0xff, 0x10, 0xab]))
    private let textSchema = SchemaDeclaration(kitID: "Mode2Text", version: 1, tables: [
        TableDeclaration(name: "drawers", columns: [.text("content")], primaryKey: [])
    ])

    @Test func sealedBlobInProtectedTextColumnBindsAsLowercaseHexText() {
        #expect(PostgreSQLRowStore.bindValue(
            schema: textSchema, table: "drawers", column: "content", value: blob, config: config
        ) == .text("\\x00ff10ab"))
    }

    @Test func sealedBlobInProtectedColumnBindsAsHexTextWithNoSchema() {
        #expect(PostgreSQLRowStore.bindValue(
            schema: nil, table: "drawers", column: "content", value: blob, config: config
        ) == .text("\\x00ff10ab"))
    }

    @Test func sealedBlobBindsUnchangedWhenTheColumnIsDeclaredNonText() {
        let schemas = [
            SchemaDeclaration(kitID: "Blob", version: 1, tables: [
                TableDeclaration(name: "drawers", columns: [ColumnDeclaration(name: "content", type: .blob)], primaryKey: [])
            ]),
            SchemaDeclaration(kitID: "GeneratedBlob", version: 1, tables: [
                TableDeclaration(name: "drawers", columns: [.text("id")], primaryKey: [], generatedColumns: [
                    GeneratedColumn(name: "content", type: .blob, expression: .column("id"))
                ])
            ])
        ]
        for schema in schemas {
            #expect(PostgreSQLRowStore.bindValue(
                schema: schema, table: "drawers", column: "content", value: blob, config: config
            ) == blob)
        }
    }

    @Test func blobBindsUnchangedOutsideRowEncryption() {
        for mode in [EstateEncryptionConfig.plaintext, EstateEncryptionConfig(.fullDatabase)] {
            #expect(PostgreSQLRowStore.bindValue(
                schema: textSchema, table: "drawers", column: "content", value: blob, config: mode
            ) == blob)
        }
    }

    @Test func blobBindsUnchangedInAnUnprotectedColumn() {
        for (table, column) in [("drawers", "content_hash"), ("kg_facts", "subject")] {
            #expect(PostgreSQLRowStore.bindValue(
                schema: nil, table: table, column: column, value: blob, config: config
            ) == blob)
        }
    }

    @Test func textInAProtectedColumnBindsUnchanged() {
        #expect(PostgreSQLRowStore.bindValue(
            schema: textSchema, table: "drawers", column: "content", value: .text("ordinary text"), config: config
        ) == .text("ordinary text"))
    }
}
