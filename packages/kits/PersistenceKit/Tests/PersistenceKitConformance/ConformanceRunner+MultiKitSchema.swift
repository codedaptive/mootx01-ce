// ConformanceRunner+MultiKitSchema.swift

import Testing
import Foundation
import PersistenceKit
import SubstrateTypes

extension ConformanceRunner {
    // MARK: - Multi-kit schema fixtures

    /// Verifies that two kits sharing one storage instance track their schema
    /// versions independently. Kit A migrates to version 2; Kit B stays at
    /// version 1. `currentSchemaVersion(for:)` must return the correct version
    /// for each kit, and the values must differ.
    func multiKitSchemaFixtures() async throws {
        let storage = try await factory()

        // Kit A starts at version 1, migrates to version 2.
        let schemaA_v1 = SchemaDeclaration(
            kitID: "ConformanceKitA",
            version: 1,
            tables: [
                TableDeclaration(
                    name: "kit_a_items",
                    columns: [.uuid("id"), .text("name")],
                    primaryKey: ["id"]
                )
            ]
        )
        let schemaA_v2 = SchemaDeclaration(
            kitID: "ConformanceKitA",
            version: 2,
            tables: [
                TableDeclaration(
                    name: "kit_a_items",
                    columns: [.uuid("id"), .text("name"), .text("note", nullable: true)],
                    primaryKey: ["id"]
                )
            ],
            migrations: [
                Migration(fromVersion: 1, toVersion: 2, operations: [
                    .addColumn(table: "kit_a_items", column: .text("note", nullable: true))
                ])
            ]
        )

        // Kit B stays at version 1.
        let schemaB_v1 = SchemaDeclaration(
            kitID: "ConformanceKitB",
            version: 1,
            tables: [
                TableDeclaration(
                    name: "kit_b_items",
                    columns: [.uuid("id"), .int("count")],
                    primaryKey: ["id"]
                )
            ]
        )

        try await storage.open(schema: schemaA_v1)
        try await migrate(storage, schemaA_v2)
        try await storage.open(schema: schemaB_v1)

        let vA = try await storage.currentSchemaVersion(for: "ConformanceKitA")
        let vB = try await storage.currentSchemaVersion(for: "ConformanceKitB")

        #expect(vA == 2, "\(backendName): Kit A migrated to version 2")
        #expect(vB == 1, "\(backendName): Kit B stays at version 1")
        #expect(vA != vB, "\(backendName): per-kit versions are independent")

        // No-arg method still returns a value ≥ either kit's version.
        let global = try await storage.currentSchemaVersion()
        #expect(global >= vA, "\(backendName): global version ≥ Kit A version")

        await storage.close()
    }

    // MARK: - Fresh-open addColumn idempotence

    /// Opening a FRESH database directly at a schema whose latest table already
    /// declares the column an addColumn migration adds must succeed on every
    /// backend. The open path creates each table at the latest schema first, then
    /// replays migrations from version 0 — so the addColumn targets a column that
    /// already exists. The emitter must treat addColumn idempotently (ADD COLUMN
    /// IF NOT EXISTS semantics), mirroring CREATE TABLE IF NOT EXISTS.
    func freshOpenAddColumnIdempotentFixtures() async throws {
        let storage = try await factory()
        let schemaV2 = SchemaDeclaration(
            kitID: "ConformanceFreshAddColumn",
            version: 2,
            tables: [
                TableDeclaration(
                    name: "fresh_items",
                    // Latest schema already carries the column the migration adds.
                    columns: [.uuid("id"), .text("name"), .text("note", nullable: true)],
                    primaryKey: ["id"]
                )
            ],
            migrations: [
                Migration(fromVersion: 1, toVersion: 2, operations: [
                    .addColumn(table: "fresh_items", column: .text("note", nullable: true))
                ])
            ]
        )
        // Direct open on a brand-new store — addColumn replays against a table
        // that already has `note`. Must succeed, not throw "duplicate column".
        try await storage.open(schema: schemaV2)
        let version = try await storage.currentSchemaVersion(for: "ConformanceFreshAddColumn")
        #expect(version == 2, "\(backendName): fresh open with addColumn migration reaches version 2")
        await storage.close()
    }

    /// Two kits on one storage: after kit B opens, kit A's rows still read
    /// back with their typed values. A backend that kept only the last
    /// declaration would read kit A's table with no column list or types.
    func multiKitReadFixtures() async throws {
        let a = SchemaDeclaration(kitID: "ConformanceReadKitA", version: 1, tables: [
            TableDeclaration(name: "mk_a_items", columns: [.uuid("id"), .text("label"), .timestamp("at")], primaryKey: ["id"])
        ])
        let b = SchemaDeclaration(kitID: "ConformanceReadKitB", version: 1, tables: [
            TableDeclaration(name: "mk_b_items", columns: [.uuid("id"), .int("count")], primaryKey: ["id"])
        ])
        let storage = try await factory()
        try await storage.open(schema: a)
        let id = UUID()
        let at = Date(timeIntervalSince1970: 1_700_000_000.123)
        _ = try await storage.rowStore.insert(table: "mk_a_items", values: ["id": .uuid(id), "label": .text("kept"), "at": .timestamp(at)])
        try await storage.open(schema: b)
        let rows = try await storage.rowStore.query(table: "mk_a_items")
        #expect(rows.count == 1, "\(backendName): kit A's row")
        #expect(rows.first?["id"] == .uuid(id), "\(backendName): id")
        #expect(rows.first?["label"] == .text("kept"), "\(backendName): label")
        if case .timestamp(let read)? = rows.first?["at"] {
            #expect(abs(read.timeIntervalSince(at)) < 0.001, "\(backendName): at")
        } else {
            Issue.record("\(backendName): at reads as a timestamp, got \(String(describing: rows.first?["at"]))")
        }
        await storage.close()
    }
}
