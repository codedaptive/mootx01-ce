import Foundation
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitTestSupport
import SQLCipher
import Testing

extension MigrationLayouts {

    static let dropKitID = "DropKit"

    static let reclaimKitID = "ReclaimKit"

    static func foreignDropFailingLayout() -> SchemaDeclaration {
        SchemaDeclaration(kitID: dropKitID, version: 3, tables: [],
            migrations: [
                Migration(fromVersion: 0, toVersion: 1, operations: []),
                Migration(fromVersion: 1, toVersion: 2, operations: [.dropTable(name: "records")]),
                Migration(fromVersion: 2, toVersion: 3, operations: [
                    .custom(sqlite: "INSERT INTO no_such_table VALUES (1)", postgresql: nil),
                ]),
            ])
    }

    static func historicalDropLayout() -> SchemaDeclaration {
        SchemaDeclaration(kitID: dropKitID, version: 2, tables: [],
            migrations: [
                Migration(fromVersion: 0, toVersion: 1, operations: []),
                Migration(fromVersion: 1, toVersion: 2, operations: [.dropTable(name: "records")]),
            ])
    }

    static func redeclaredLayout() -> SchemaDeclaration {
        SchemaDeclaration(kitID: kitID, version: 3, tables: [changedRecords],
            migrations: [
                Migration(fromVersion: 0, toVersion: 1, operations: []),
                Migration(fromVersion: 1, toVersion: 2, operations: [.dropTable(name: "records")]),
                Migration(fromVersion: 2, toVersion: 3, operations: [.createTable(changedRecords)]),
            ])
    }

    static func redeclaredFailingLayout() -> SchemaDeclaration {
        SchemaDeclaration(kitID: kitID, version: 4, tables: [changedRecords],
            migrations: [
                Migration(fromVersion: 0, toVersion: 1, operations: []),
                Migration(fromVersion: 1, toVersion: 2, operations: [.dropTable(name: "records")]),
                Migration(fromVersion: 2, toVersion: 3, operations: [.createTable(changedRecords)]),
                Migration(fromVersion: 3, toVersion: 4, operations: [
                    .custom(sqlite: "INSERT INTO no_such_table VALUES (1)", postgresql: nil),
                ]),
            ])
    }
}
