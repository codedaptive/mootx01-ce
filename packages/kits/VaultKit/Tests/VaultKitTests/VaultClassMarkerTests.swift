// VaultClassMarkerTests.swift
//
// The vault-class backfill (`VaultClassMarker.backfill`) refuses an older
// store: it throws `frozenSchemaRequiresMigration` and writes nothing.
//
// In-memory fixture storage only.

import Foundation
import Testing
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import VaultKit

@Suite("Vault-class mark")
struct VaultClassMarkerTests {

    @Test("the backfill on an older store throws frozenSchemaRequiresMigration and writes nothing", arguments: [0, 12])
    func backfillRefusesAnOlderStore(storedVersion: Int) async throws {
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        try await storage.open(schema: SchemaDeclaration(
            kitID: "VaultClassRefusalFixture", version: 1,
            tables: [TableDeclaration(name: "vault_class_refusal_fixture", columns: [
                ColumnDeclaration(name: "id", type: .text),
                ColumnDeclaration(name: "operationalBitmap", type: .bitmap)
            ], primaryKey: ["id"])]))
        if storedVersion > 0 {
            try await storage.open(schema: SchemaDeclaration(kitID: "LocusKit", version: storedVersion, tables: []))
        }
        _ = try await storage.rowStore.insert(table: "vault_class_refusal_fixture", values: [
            "id": .text("fixture"),
            "operationalBitmap": .bitmap(3)
        ])

        await #expect(throws: StorageError.frozenSchemaRequiresMigration(
            kitID: "LocusKit", storedVersion: storedVersion, declaredVersion: 25)) {
            try await VaultClassMarker.backfill(storage: storage)
        }
        let rows = try await storage.rowStore.query(table: "vault_class_refusal_fixture")
        #expect(rows.count == 1)
        #expect(rows.first?["id"] == .text("fixture"))
        #expect(rows.first?["operationalBitmap"] == .bitmap(3))
        #expect(try await storage.currentSchemaVersion(for: "LocusKit") == storedVersion)
    }
}
