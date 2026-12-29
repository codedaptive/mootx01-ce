import Testing
import Foundation
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitTestSupport

extension MigrateCacheTests {

    static let cacheConfig = EstateCacheConfig(
        enabled: true, ceilingBytes: 1_000_000, sensitivityThreshold: 2
    )

    static let thingsWithoutLegacy: [TableDeclaration] = [
        TableDeclaration(
            name: "things",
            columns: [.uuid("id"), .text("name", nullable: true)],
            primaryKey: ["id"]
        )
    ]

    static let v1 = SchemaDeclaration(
        kitID: "MigrateCache",
        version: 1,
        tables: [
            TableDeclaration(
                name: "things",
                columns: [.uuid("id"), .text("name", nullable: true), .text("legacy", nullable: true)],
                primaryKey: ["id"]
            )
        ]
    )

    static let v2 = SchemaDeclaration(
        kitID: "MigrateCache",
        version: 2,
        tables: thingsWithoutLegacy,
        migrations: [
            Migration(fromVersion: 1, toVersion: 2, operations: [
                .dropColumn(table: "things", columnName: "legacy"),
            ])
        ]
    )

    static let v3Failing = SchemaDeclaration(
        kitID: "MigrateCache",
        version: 3,
        tables: thingsWithoutLegacy,
        migrations: [
            Migration(fromVersion: 1, toVersion: 2, operations: [
                .dropColumn(table: "things", columnName: "legacy"),
            ]),
            Migration(fromVersion: 2, toVersion: 3, operations: [
                .addColumn(table: "no_such_table", column: .text("extra", nullable: true)),
            ]),
        ]
    )

    static let inventoryV1 = SchemaDeclaration(
        kitID: "MigrateCacheInventory", version: 1,
        tables: ["drawers", "nodes"].map {
            TableDeclaration(name: $0, columns: [.uuid("id"), .text("name"), .text("legacy")], primaryKey: ["id"])
        }
    )

    static let inventoryV2 = SchemaDeclaration(
        kitID: inventoryV1.kitID, version: 2,
        tables: ["drawers", "nodes"].map {
            TableDeclaration(name: $0, columns: [.uuid("id"), .text("name")], primaryKey: ["id"])
        },
        migrations: [Migration(fromVersion: 1, toVersion: 2, operations: [
            .dropColumn(table: "drawers", columnName: "legacy"),
            .dropColumn(table: "nodes", columnName: "legacy"),
        ])]
    )
}
