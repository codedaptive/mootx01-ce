// ConformanceRunner+OperationLadder.swift

import Testing
import Foundation
import PersistenceKit
import SubstrateTypes

extension ConformanceRunner {
    /// One declared hop carrying all nine `SchemaOperation` cases, run on a
    /// populated store (PERSISTENCEKIT_SPEC I-7). Version 1 holds `ops_items`
    /// (with a column to rename, one to drop, a nullable `name` and a unique
    /// index on it) and `ops_doomed`; the hop to version 2 creates `ops_new`,
    /// drops `ops_doomed`, adds `score`, renames `note` to `remark`, drops
    /// `legacy`, adds a unique index on `remark`, drops the old index, runs a
    /// per-backend custom statement and rebuilds `ops_items` to its
    /// declaration (`name` now NOT NULL). Every backend reaches version 2,
    /// creates and drops the tables, removes the dropped column, and backfills
    /// the existing row's `score` with the NOT NULL default 0. InMemory
    /// applies rename, index, custom and rebuild as no-ops (it keeps
    /// declarations, not DDL), so their effects are asserted on the durable
    /// backends only. The `score` default is asserted on every backend, since
    /// InMemory backfills it too (K-421).
    func nineOperationLadderFixtures() async throws {
        let durable = backendName != "InMemory"
        let kit = "ConformanceNineOperations"
        let schemaV1 = SchemaDeclaration(
            kitID: kit,
            version: 1,
            tables: [
                TableDeclaration(
                    name: "ops_items",
                    columns: [.uuid("id"), .text("name", nullable: true), .text("note", nullable: true),
                              .text("legacy", nullable: true)],
                    primaryKey: ["id"]
                ),
                TableDeclaration(name: "ops_doomed", columns: [.uuid("id")], primaryKey: ["id"])
            ],
            indices: [IndexDeclaration(name: "idx_ops_items_name", table: "ops_items", columns: ["name"], unique: true)]
        )
        let opsNew = TableDeclaration(name: "ops_new", columns: [.uuid("id"), .text("label")], primaryKey: ["id"])
        let score = ColumnDeclaration(name: "score", type: .int, defaultValue: .int(0))
        let schemaV2 = SchemaDeclaration(
            kitID: kit,
            version: 2,
            tables: [
                TableDeclaration(
                    name: "ops_items",
                    columns: [.uuid("id"), .text("name"), .text("remark", nullable: true), score],
                    primaryKey: ["id"]
                ),
                opsNew
            ],
            migrations: [Migration(fromVersion: 1, toVersion: 2, operations: [
                .createTable(opsNew),
                .dropTable(name: "ops_doomed"),
                .addColumn(table: "ops_items", column: score),
                .renameColumn(table: "ops_items", from: "note", to: "remark"),
                .dropColumn(table: "ops_items", columnName: "legacy"),
                .addIndex(IndexDeclaration(name: "idx_ops_items_remark", table: "ops_items", columns: ["remark"], unique: true)),
                .dropIndex(name: "idx_ops_items_name"),
                // Repairs every NULL name before the rebuild makes it NOT NULL.
                .custom(sqlite: #"UPDATE "ops_items" SET "name" = 'custom'"#,
                        postgresql: #"UPDATE "ops_items" SET "name" = 'custom'"#),
                .rebuildTable(name: "ops_items")
            ])]
        )

        let storage = try await factory()
        try await storage.open(schema: schemaV1)
        _ = try await storage.rowStore.insert(table: "ops_items", values: [
            "id": .uuid(UUID()), "name": .null, "note": .text("n1"), "legacy": .text("old")
        ])
        _ = try await storage.rowStore.insert(table: "ops_doomed", values: ["id": .uuid(UUID())])

        try await migrate(storage, schemaV2)
        #expect(try await storage.currentSchemaVersion(for: kit) == 2, "\(backendName): version 2")

        // createTable / dropTable.
        _ = try await storage.rowStore.insert(table: "ops_new", values: ["id": .uuid(UUID()), "label": .text("new")])
        await #expect(throws: (any Error).self, "\(backendName): ops_doomed is dropped") {
            _ = try await storage.rowStore.query(table: "ops_doomed")
        }
        // dropColumn.
        let rows = try await storage.rowStore.query(table: "ops_items")
        #expect(rows.count == 1, "\(backendName): the row survives the hop")
        #expect(rows.first?["legacy"] == nil, "\(backendName): legacy is dropped")
        // addColumn default: every backend writes the NOT NULL default into the existing row.
        #expect(rows.first?["score"] == .int(0), "\(backendName): score default")

        if durable {
            // renameColumn, custom.
            #expect(rows.first?["remark"] == .text("n1"), "\(backendName): note renamed")
            #expect(rows.first?["note"] == nil, "\(backendName): no note column")
            #expect(rows.first?["name"] == .text("custom"), "\(backendName): custom ran")
            func insert(_ name: TypedValue, _ remark: String) async throws {
                _ = try await storage.rowStore.insert(table: "ops_items", values: [
                    "id": .uuid(UUID()), "name": name, "remark": .text(remark)
                ])
            }
            // dropIndex: a second 'custom' name is accepted.
            try await insert(.text("custom"), "n2")
            // addIndex: a duplicate remark is refused.
            do {
                try await insert(.text("other"), "n1")
                Issue.record("\(backendName): the unique remark index exists")
            } catch StorageError.duplicateKey {
            }
            // rebuildTable: name is NOT NULL now.
            await #expect(throws: (any Error).self, "\(backendName): name is NOT NULL after the rebuild") {
                try await insert(.null, "n3")
            }
        }
        // A second migrate is a no-op.
        try await migrate(storage, schemaV2)
        #expect(try await storage.currentSchemaVersion(for: kit) == 2)
        await storage.close()
    }

    /// A ladder that ends below the declared version still records the
    /// declared version (PERSISTENCEKIT_SPEC I-7, final stamp): the store
    /// opens at 1, the one hop goes 1 -> 2, the declaration is 3, and the kit
    /// reads 3 with the hop's column present.
    func shortLadderStampFixtures() async throws {
        let kit = "ConformanceShortLadder"
        let v1 = SchemaDeclaration(kitID: kit, version: 1, tables: [
            TableDeclaration(name: "short_items", columns: [.uuid("id")], primaryKey: ["id"])
        ])
        let v3 = SchemaDeclaration(
            kitID: kit, version: 3,
            tables: [TableDeclaration(name: "short_items", columns: [.uuid("id"), .text("note", nullable: true)], primaryKey: ["id"])],
            migrations: [Migration(fromVersion: 1, toVersion: 2, operations: [
                .addColumn(table: "short_items", column: .text("note", nullable: true))
            ])]
        )
        let storage = try await factory()
        try await storage.open(schema: v1)
        try await migrate(storage, v3)
        #expect(try await storage.currentSchemaVersion(for: kit) == 3, "\(backendName): the declared version is recorded")
        #expect(try await storage.currentSchemaVersion() >= 3, "\(backendName): the global key is at least 3")
        _ = try await storage.rowStore.insert(table: "short_items", values: ["id": .uuid(UUID()), "note": .text("added")])
        await storage.close()
    }
}
