import PersistenceKitSchemaMigrations
@testable import PersistenceKitPostgreSQL
import PersistenceKitPostgreSQLTestSupport
import Foundation
import PersistenceKit
import Testing


extension PostgreSQLIndexAfterLadderTests {
    static let kitID = "pk_index_after_ladder_swift"
    static let table = "pk_ial_state_swift"
    static let indexName = "idx_pk_ial_swift_shared_rows_retained"
    static let versionKey = "schema_version:pk_index_after_ladder_swift"

    static let v1 = SchemaDeclaration(kitID: kitID, version: 1, tables: [
        TableDeclaration(name: table, columns: [.text("content_id"), .text("payload")],
                         primaryKey: ["content_id"]),
    ])

    static func v2(indices: [IndexDeclaration] = []) -> SchemaDeclaration {
        SchemaDeclaration(kitID: kitID, version: 2, tables: [
            TableDeclaration(name: table,
                             columns: [.text("content_id"), .text("payload"), .bitmap("operational_bitmap")],
                             primaryKey: ["content_id"]),
        ], indices: indices, migrations: [
            Migration(fromVersion: 1, toVersion: 2, operations: [
                .addColumn(table: table, column: .bitmap("operational_bitmap")),
            ]),
        ])
    }

    static let indexDeclaration = IndexDeclaration(
        name: indexName, table: table, columns: ["content_id"],
        predicate: .bitmaskAll(Column(table: table, name: "operational_bitmap"), mask: 65537))

    func makeStorage(_ url: String, estateID: UUID = UUID()) -> PostgreSQLStorage {
        PostgreSQLStorage(configuration: EstateConfiguration(
            estateID: estateID, backend: .postgresql(connectionString: url, poolSize: 1)))
    }

    static func resetFixture(in url: String) async throws {
        let schema = PostgreSQLStorage.estateSchemaName
        _ = try await PostgreSQLTestDatabase.strings(
            "DROP TABLE IF EXISTS \"\(schema)\".\"\(table)\"", in: url)
        _ = try await PostgreSQLTestDatabase.strings("""
            DO $$ BEGIN
              IF to_regclass('"\(schema)"."_storagekit_meta"') IS NOT NULL THEN
                DELETE FROM "\(schema)"."_storagekit_meta" WHERE "key" = '\(versionKey)';
              END IF;
            END $$
            """, in: url)
    }
}
