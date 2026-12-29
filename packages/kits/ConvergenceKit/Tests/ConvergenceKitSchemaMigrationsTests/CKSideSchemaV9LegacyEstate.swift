import Foundation
import PersistenceKit
import PersistenceKitInMemory

enum CKSideSchemaV9LegacyEstate {

    static func make() async throws -> any Storage {
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        try await storage.open(schema: SchemaDeclaration(
            kitID: "TestKit",
            version: 1,
            tables: [
                TableDeclaration(name: "items", columns: [.uuid("id"), .text("note"), .bitmap("flags")],
                                 primaryKey: ["id"]),
                TableDeclaration(name: "notes", columns: [.uuid("id"), .text("body")], primaryKey: ["id"]),
            ],
            indices: [],
            migrations: []
        ))
        try await storage.migrate(to: v9SideSchema)
        for seed in metaSeeds {
            _ = try await storage.rowStore.upsertSync(
                table: "_ck_sync_meta",
                values: [
                    "table_name": .text(seed.table),
                    "primary_key": .text(seed.key),
                    "sync_hlc": .int(seed.packed),
                    "schema_version": .int(1),
                    "is_deleted": .int(seed.deleted),
                    "kit_id": .text("TestKit"),
                ],
                conflictColumns: ["table_name", "primary_key"]
            )
        }
        _ = try await storage.rowStore.upsertSync(
            table: "_ck_sync_meta_cols",
            values: [
                "table_name": .text("items"),
                "primary_key": .text("00000000-0000-0000-0000-0000000000A2"),
                "column_name": .text("note"),
                "col_hlc": .int(0),
            ],
            conflictColumns: ["table_name", "primary_key", "column_name"]
        )
        _ = try await storage.rowStore.upsertSync(
            table: "_ck_change_token",
            values: [
                "zone_name": .text("CVK-UNRELATED-ZONE"),
                "token": .blob(Data([1, 2, 3])),
                "updated_at": .text("2026-10-25T00:00:00Z"),
            ],
            conflictColumns: ["zone_name"]
        )
        return storage
    }

    private static let metaSeeds: [(table: String, key: String, packed: Int64, deleted: Int64)] = [
        ("items", "00000000-0000-0000-0000-0000000000A1", 0, 0),
        ("items", "00000000-0000-0000-0000-0000000000A2", 0x0F12_3412_3456_789A, 0),
        ("items", "00000000-0000-0000-0000-0000000000A3", 0, 1),
        ("items", "00000000-0000-0000-0000-0000000000A4", 0x0300_0200_0000_0042, 1),
        ("notes", "00000000-0000-0000-0000-0000000000A2", 0x0300_0200_0000_0042, 0),
    ]

    private static let v9SideSchema = SchemaDeclaration(
        kitID: "ConvergenceKit",
        version: 9,
        tables: [
            TableDeclaration(
                name: "_ck_sync_meta",
                columns: [
                    ColumnDeclaration(name: "table_name", type: .text, nullable: false),
                    ColumnDeclaration(name: "primary_key", type: .text, nullable: false),
                    ColumnDeclaration(name: "sync_hlc", type: .int, nullable: false, defaultValue: .int(0)),
                    ColumnDeclaration(name: "schema_version", type: .int, nullable: false, defaultValue: .int(0)),
                    ColumnDeclaration(name: "is_deleted", type: .int, nullable: false, defaultValue: .int(0)),
                    ColumnDeclaration(name: "kit_id", type: .text, nullable: false, defaultValue: .text("")),
                ],
                primaryKey: ["table_name", "primary_key"]
            ),
            TableDeclaration(
                name: "_ck_sync_meta_cols",
                columns: [
                    ColumnDeclaration(name: "table_name", type: .text, nullable: false),
                    ColumnDeclaration(name: "primary_key", type: .text, nullable: false),
                    ColumnDeclaration(name: "column_name", type: .text, nullable: false),
                    ColumnDeclaration(name: "col_hlc", type: .int, nullable: false, defaultValue: .int(0)),
                ],
                primaryKey: ["table_name", "primary_key", "column_name"]
            ),
            TableDeclaration(
                name: "_ck_change_token",
                columns: [
                    ColumnDeclaration(name: "zone_name", type: .text, nullable: false),
                    ColumnDeclaration(name: "token", type: .blob, nullable: false),
                    ColumnDeclaration(name: "updated_at", type: .text, nullable: false),
                ],
                primaryKey: ["zone_name"]
            ),
        ],
        indices: [],
        migrations: []
    )
}
