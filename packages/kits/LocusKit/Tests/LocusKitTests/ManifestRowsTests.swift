// ManifestRowsTests.swift
//
// `ManifestRows` guards its reads on LocusKit's schema-version ledger
// (`currentSchemaVersion(for:)`). PersistenceKit reads an absent ledger as 0,
// so a SQLite storage that was never opened has no manifest: `exists` is false
// and `values` reads empty. A storage opened with `LocusKitSchema` holding a
// manifest row reads that row back through `values`. Removal refuses an identity
// key and leaves every requested row intact.

import Foundation
import Testing
import PersistenceKit
import PersistenceKitSQLite
@testable import LocusKit

@Suite("ManifestRows reads no manifest on an unopened storage and the stored rows on an opened one",
       .scratchDirectory)
struct ManifestRowsTests {

    @Test("a never-opened SQLite storage has no manifest: exists is false and values is empty")
    func anUnopenedStorageHasNoManifest() async throws {
        let storage = TestStorage.sqlite(TestStorage.tempURL())
        #expect(try await !ManifestRows.exists(in: storage))
        #expect(try await ManifestRows.values(in: storage, matching: { _ in true }).isEmpty)
        await storage.close()
    }

    @Test("a storage opened with LocusKit's schema reads its manifest row back through values")
    func anOpenedStorageReadsItsManifestRow() async throws {
        let storage = TestStorage.sqlite(TestStorage.tempURL())
        try await storage.open(schema: LocusKitSchema.schema)
        _ = try await storage.rowStore.insert(table: ManifestRows.tableName, values: [
            "key": .text("test.preference"), "value": .text("on")])
        #expect(try await ManifestRows.exists(in: storage))
        let values = try await ManifestRows.values(in: storage, matching: { $0 == "test.preference" })
        #expect(values == ["test.preference": "on"])
        await storage.close()
    }

    /// A removal containing an identity key refuses the whole request without deleting either row.
    @Test
    func removalRefusesIdentityAndRemovesNothing() async throws {
        let storage = TestStorage.sqlite(TestStorage.tempURL())
        try await storage.open(schema: LocusKitSchema.schema)
        let identityKey = ManifestKey.estateUUID.rawValue
        let identity = "f1234567-1234-4567-8123-123456789abc"
        _ = try await storage.rowStore.insert(table: ManifestRows.tableName, values: [
            "key": .text("consolidation"), "value": .text("off")])
        _ = try await storage.rowStore.insert(table: ManifestRows.tableName, values: [
            "key": .text(identityKey), "value": .text(identity)])
        let expected = ["consolidation": "off", identityKey: identity]
        #expect(try await ManifestRows.values(in: storage, matching: { _ in true }) == expected)
        await #expect(throws: LocusKitError.invalidContent(
            "manifest key '\(identityKey)' is estate identity and is never removed")) {
            try await ManifestRows.remove(["consolidation", identityKey], from: storage)
        }
        #expect(try await ManifestRows.values(in: storage, matching: { _ in true }) == expected)
        await storage.close()
    }
}
