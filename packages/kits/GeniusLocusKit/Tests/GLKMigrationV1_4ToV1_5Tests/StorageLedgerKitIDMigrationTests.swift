#if GLK_MIGRATION_V1_4_TO_V1_5

import Foundation
import GeniusLocusKitTestSupport
import LocusKit
import PersistenceKit
import PersistenceKitSchemaMigrations
import PersistenceKitInMemory
import PersistenceKitSQLite
import SynapseKit
import Testing
@testable import GeniusLocusKitSchemaMigrations

@testable import GeniusLocusKit

// Tests 1-3 are here; 4-7 are in StorageLedgerKitIDMigrationTests+EdgeCases.swift, 8 in
// StorageLedgerKitIDMigrationTests+SQLiteReplay.swift, and the estate helpers in the Support file.

@Suite("StorageLedgerKitIDMigration", .serialized)
struct StorageLedgerKitIDMigrationTests {

    // MARK: §1 Core: the rows move, nothing else changes, v1_5 stamped

    @Test
    func v1_4EstateRowsMoveToTheirNewIds() async throws {
        let (kit, handle, storage) = try await makeEstate(stampedAt: .v1_4)
        try await seedLedger(storage, kitID: "Bystander", version: 9)
        let locusBefore = try await version(storage, "LocusKit")
        #expect(try await version(storage, pairs.vectorStore.from) == 6)
        #expect(try await version(storage, pairs.representationClaims.from) == 1)
        #expect(try await version(storage, pairs.vectorStore.to) == 0)

        let prep = try await GLKMigrationCatalog.upgrade(kit: kit, handle: handle, admission: mintSchemaUpgradeAdmission(), queue: makeInMemoryQueue(), now: testNow)
        // The chain continues past this capsule to the current format.
        #expect(prep.format == .current)
        // Every historical chain ends in the 1.15 -> 1.16 derivation quality rank capsule,
        // which reports the preparation as migrated.
        #expect(prep.migrated == true)
        #expect(try await EstateFormatStore(storage: storage).readIfPresent() == .current)

        #expect(try await version(storage, pairs.vectorStore.to) == VectorStore.schemaDeclaration.version)
        #expect(try await version(storage, pairs.representationClaims.to) == 1)
        #expect(try await version(storage, pairs.vectorStore.from) == 0)
        #expect(try await version(storage, pairs.representationClaims.from) == 0)
        #expect(try await version(storage, "Bystander") == 9)
        #expect(try await version(storage, "LocusKit") == locusBefore)
    }

    // MARK: §2 Idempotence

    @Test
    func prepareTwiceIsNoOpAndDirectRerunReportsNoRow() async throws {
        let (kit, handle, storage) = try await makeEstate(stampedAt: .v1_4)
        let first = try await GLKMigrationCatalog.upgrade(kit: kit, handle: handle, admission: mintSchemaUpgradeAdmission(), queue: makeInMemoryQueue(), now: testNow)
        #expect(first.format == .current)
        let second = try await GLKMigrationCatalog.upgrade(kit: kit, handle: handle, admission: mintSchemaUpgradeAdmission(), queue: makeInMemoryQueue(), now: testNow)
        #expect(second.format == .current)
        #expect(second.migrated == false)

        // The capsule on its own: no rows to move, and its own stamp (v1_5)
        // is what it writes, whatever the chain wrote after it.
        let report = try await kit.runStorageLedgerKitIDMigration(handle: handle, now: testNow)
        #expect(report == StorageLedgerKitIDMigrationReport(vectorStore: .noRow, representationClaims: .noRow))
        #expect(try await EstateFormatStore(storage: storage).readIfPresent() == .v1_5)
        #expect(try await version(storage, pairs.vectorStore.to) == VectorStore.schemaDeclaration.version)
        #expect(try await version(storage, pairs.representationClaims.to) == 1)
    }

    // MARK: §3 No vector rows: nothing created, still stamped

    @Test
    func estateWithoutVectorRowsIsStampedWithoutChange() async throws {
        let (kit, handle, storage) = try await makeEstate(stampedAt: .v1_4, withOldRows: false)
        let report = try await kit.runStorageLedgerKitIDMigration(handle: handle, now: testNow)
        #expect(report == StorageLedgerKitIDMigrationReport(vectorStore: .noRow, representationClaims: .noRow))
        #expect(try await EstateFormatStore(storage: storage).readIfPresent() == .v1_5)
        #expect(try await version(storage, pairs.vectorStore.to) == 0)
        #expect(try await version(storage, pairs.vectorStore.from) == 0)
        #expect(try await version(storage, pairs.representationClaims.to) == 0)
        #expect(try await version(storage, pairs.representationClaims.from) == 0)
    }

}

#endif // GLK_MIGRATION_V1_4_TO_V1_5
