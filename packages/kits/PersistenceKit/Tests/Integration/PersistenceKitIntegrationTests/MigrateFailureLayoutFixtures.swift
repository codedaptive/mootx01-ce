import Foundation
import PersistenceKit
@testable import PersistenceKitPostgreSQL
import PersistenceKitPostgreSQLTestSupport
import Testing

extension PostgreSQLMigrateFailureDeclarationsTests {
    static let kitID = "PGMigrateOwner"

    static let refID = UUID(uuidString: "5E1F0000-0000-4000-8000-000000000001")!

    static let baseRecords = TableDeclaration(
        name: "records", columns: [.uuid("id"), .text("name")], primaryKey: ["id"])

    static let changedRecords = TableDeclaration(
        name: "records", columns: [.uuid("id"), .text("name"), .uuid("ref_id", nullable: true)],
        primaryKey: ["id"])

    static let scoreColumn = ColumnDeclaration(
        name: "score", type: .int, nullable: false, defaultValue: .int(0))

    static let pinnedRecords = TableDeclaration(
        name: "records", columns: [.uuid("id"), .text("name"), scoreColumn, .uuid("ref_id")],
        primaryKey: ["id"])

    static let laterRecords = TableDeclaration(
        name: "records",
        columns: [.uuid("id"), .text("name"), .uuid("ref_id", nullable: true), scoreColumn, .uuid("tag")],
        primaryKey: ["id"])

    static let sideTable = TableDeclaration(
        name: "side_table", columns: [.uuid("id"), .text("note")], primaryKey: ["id"])

    static let linkedTable = TableDeclaration(
        name: "linked", columns: [.uuid("id"), .uuid("ref_id", nullable: true)], primaryKey: ["id"])

    static func baseLayout() -> SchemaDeclaration {
        SchemaDeclaration(kitID: kitID, version: 1, tables: [baseRecords],
            migrations: [Migration(fromVersion: 0, toVersion: 1, operations: [])])
    }

    static func holeLayout() -> SchemaDeclaration {
        SchemaDeclaration(kitID: kitID, version: 3, tables: [changedRecords, sideTable],
            migrations: [
                Migration(fromVersion: 0, toVersion: 1, operations: []),
                Migration(fromVersion: 2, toVersion: 3, operations: [
                    .addColumn(table: "records", column: .uuid("ref_id", nullable: true)),
                ]),
            ])
    }

    static func failingLayout() -> SchemaDeclaration {
        SchemaDeclaration(kitID: kitID, version: 2, tables: [pinnedRecords],
            migrations: [Migration(fromVersion: 1, toVersion: 2, operations: [
                .addColumn(table: "records", column: scoreColumn),
                .addColumn(table: "records", column: .uuid("ref_id")),
            ])])
    }

    static func firstHopFailingLayout() -> SchemaDeclaration {
        SchemaDeclaration(kitID: kitID, version: 2, tables: [pinnedRecords, sideTable],
            migrations: [Migration(fromVersion: 1, toVersion: 2, operations: [
                .addColumn(table: "records", column: scoreColumn),
                .addColumn(table: "records", column: .uuid("ref_id")),
            ])])
    }

    static func laterHopFailingLayout() -> SchemaDeclaration {
        SchemaDeclaration(kitID: kitID, version: 3, tables: [laterRecords, linkedTable],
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
}
