import Foundation
import PersistenceKit
@testable import PersistenceKitPostgreSQL
import PersistenceKitPostgreSQLTestSupport
import Testing

extension PostgreSQLMigrateFailureDeclarationsTests {
    static let recordsNameIndex = IndexDeclaration(
        name: "records_name_idx", table: "records", columns: ["name"])

    static func seedLayout() -> SchemaDeclaration {
        SchemaDeclaration(kitID: Self.kitID, version: 1, tables: [baseRecords],
            migrations: [Migration(fromVersion: 0, toVersion: 1, operations: [])])
    }

    static func nilStartLayout() -> SchemaDeclaration {
        SchemaDeclaration(kitID: kitID, version: 3, tables: [laterRecords], indices: [recordsNameIndex],
            migrations: [
                Migration(fromVersion: 0, toVersion: 1, operations: []),
                Migration(fromVersion: 1, toVersion: 2, operations: [
                    .addColumn(table: "records", column: .uuid("ref_id", nullable: true)),
                ]),
                Migration(fromVersion: 2, toVersion: 3, operations: [
                    .addColumn(table: "records", column: scoreColumn),
                    .addColumn(table: "records", column: .uuid("tag")),
                ]),
            ])
    }

    static func ladder(_ migrations: [Migration]) -> [String] {
        migrations.map { "\($0.fromVersion)->\($0.toVersion)" }
    }
}
