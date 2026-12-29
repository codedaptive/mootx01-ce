import Foundation
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitTestSupport
import SQLCipher
import Testing

extension MigrationLayouts {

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
        SchemaDeclaration(kitID: kitID, version: 2, tables: [changedRecords],
            migrations: [Migration(fromVersion: 1, toVersion: 2, operations: [
                .addColumn(table: "records", column: .uuid("ref_id", nullable: true)),
                .custom(sqlite: "INSERT INTO no_such_table VALUES (1)", postgresql: nil),
            ])])
    }

    static func firstHopFailingLayout() -> SchemaDeclaration {
        SchemaDeclaration(kitID: kitID, version: 2, tables: [pinnedRecords, sideTable],
            migrations: [
                Migration(fromVersion: 0, toVersion: 1, operations: []),
                Migration(fromVersion: 1, toVersion: 2, operations: [
                    .addColumn(table: "records", column: scoreColumn),
                    .addColumn(table: "records", column: .uuid("ref_id")),
                ]),
            ])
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

    static func succeedingLayout() -> SchemaDeclaration {
        SchemaDeclaration(kitID: kitID, version: 2, tables: [changedRecords],
            migrations: [Migration(fromVersion: 1, toVersion: 2, operations: [
                .addColumn(table: "records", column: .uuid("ref_id", nullable: true)),
            ])])
    }

    static func reopenedLayout() -> SchemaDeclaration {
        SchemaDeclaration(kitID: kitID, version: 2, tables: [reopenedRecords])
    }
}
