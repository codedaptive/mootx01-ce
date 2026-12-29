
import Testing
import Foundation
import SubstrateTypes
import PersistenceKit
@testable import PersistenceKitSQLite
import SQLCipher
import PersistenceKitTestSupport

extension SQLiteBasicTests {

    @Test func schemasFromMultipleKitsRetainTypedValues() async throws {
        let storage = try makeStorage()
        let applicationSchema = SchemaDeclaration(
            kitID: "ApplicationKit",
            version: 1,
            tables: [
                TableDeclaration(
                    name: "application_rows",
                    columns: [
                        .uuid("id"),
                        .timestamp("created_at"),
                        .bitmap("flags"),
                    ],
                    primaryKey: ["id"]
                )
            ]
        )
        let sideSchema = SchemaDeclaration(
            kitID: "SideKit",
            version: 1,
            tables: [
                TableDeclaration(
                    name: "_side_rows",
                    columns: [
                        .uuid("id"),
                        .timestamp("created_at"),
                        .bitmap("flags"),
                    ],
                    primaryKey: ["id"]
                )
            ]
        )

        try await storage.open(schema: applicationSchema)
        try await storage.migrate(to: sideSchema)

        let applicationID = UUID()
        let sideID = UUID()
        let createdAt = Date(timeIntervalSince1970: 1_750_000_000)
        _ = try await storage.rowStore.insert(
            table: "application_rows",
            values: [
                "id": .uuid(applicationID),
                "created_at": .timestamp(createdAt),
                "flags": .bitmap(0x05),
            ]
        )
        _ = try await storage.rowStore.insert(
            table: "_side_rows",
            values: [
                "id": .uuid(sideID),
                "created_at": .timestamp(createdAt),
                "flags": .bitmap(0x0A),
            ]
        )

        let applicationRows = try await storage.rowStore.query(
            table: "application_rows", where: nil
        )
        #expect(applicationRows.count == 1)
        #expect(applicationRows[0]["id"] == .uuid(applicationID))
        #expect(applicationRows[0]["created_at"] == .timestamp(createdAt))
        #expect(applicationRows[0]["flags"] == .bitmap(0x05))

        let transactionalSideRows = try await storage.transaction { transaction in
            try await transaction.rowStore.query(table: "_side_rows", where: nil)
        }
        #expect(transactionalSideRows.count == 1)
        #expect(transactionalSideRows[0]["id"] == .uuid(sideID))
        #expect(transactionalSideRows[0]["created_at"] == .timestamp(createdAt))
        #expect(transactionalSideRows[0]["flags"] == .bitmap(0x0A))
        await storage.close()
    }

    @Test func conflictingCrossKitTableDeclarationsFail() async throws {
        let storage = try makeStorage()
        let ownerSchema = SchemaDeclaration(
            kitID: "OwnerKit",
            version: 1,
            tables: [
                TableDeclaration(
                    name: "shared_rows",
                    columns: [.uuid("id")],
                    primaryKey: ["id"]
                )
            ]
        )
        let conflictingSchema = SchemaDeclaration(
            kitID: "ConflictingKit",
            version: 1,
            tables: [
                TableDeclaration(
                    name: "shared_rows",
                    columns: [.text("id")],
                    primaryKey: ["id"]
                )
            ]
        )
        try await storage.open(schema: ownerSchema)

        do {
            try await storage.migrate(to: conflictingSchema)
            Issue.record("expected conflicting cross-kit declaration to fail")
        } catch let StorageError.constraintViolation(detail) {
            #expect(detail.contains("shared_rows"))
            #expect(detail.contains("OwnerKit"))
            #expect(detail.contains("ConflictingKit"))
        } catch {
            Issue.record("unexpected error: \(error)")
        }
        await storage.close()
    }

    @Test func freshOpenWithAddColumnMigrationIsIdempotent() async throws {
        let storage = try makeStorage()
        let schemaV2 = SchemaDeclaration(
            kitID: "TestKit",
            version: 2,
            tables: [
                TableDeclaration(
                    name: "drawers",
                    columns: [
                        .uuid("row_id"),
                        .bitmap("adjective"),
                        .bitmap("operational"),
                        .bitmap("provenance"),
                        .text("verbatim"),
                        .timestamp("captured_at"),
                        .text("notes", nullable: true)
                    ],
                    primaryKey: ["row_id"]
                )
            ],
            migrations: [
                Migration(
                    fromVersion: 1,
                    toVersion: 2,
                    operations: [
                        .addColumn(table: "drawers", column: .text("notes", nullable: true))
                    ]
                )
            ]
        )
        try await storage.open(schema: schemaV2)
        let version = try await storage.currentSchemaVersion()
        #expect(version == 2)
        await storage.close()
    }
}
