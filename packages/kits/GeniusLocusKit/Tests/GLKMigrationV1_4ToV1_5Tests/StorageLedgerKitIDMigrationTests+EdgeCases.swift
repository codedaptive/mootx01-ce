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

// StorageLedgerKitIDMigrationTests: rows under both ids, the unstamped refusal, the full chain from
// v1_0, and the pairs pinned to the SynapseKit constants.

extension StorageLedgerKitIDMigrationTests {

    // MARK: §4 Rows under both ids are reported and left alone

    @Test
    func rowsUnderBothIdsAreAConflictLeftInPlace() async throws {
        let (kit, handle, storage) = try await makeEstate(stampedAt: .v1_4)
        try await seedLedger(storage, kitID: pairs.vectorStore.to, version: 6)

        let report = try await kit.rewriteStorageLedgerKitIDs(handle: handle)
        #expect(report.vectorStore == .conflict(oldVersion: 6, newVersion: 6))
        #expect(report.representationClaims == .renamed(version: 1))
        #expect(try await version(storage, pairs.vectorStore.from) == 6)
        #expect(try await version(storage, pairs.vectorStore.to) == 6)

        // The stamp still advances: the conflict is reported, never a refusal.
        _ = try await kit.runStorageLedgerKitIDMigration(handle: handle, now: testNow)
        #expect(try await EstateFormatStore(storage: storage).readIfPresent() == .v1_5)
    }

    // MARK: §5 Unstamped estate (nil stamp): refused, never stamped (S-195, S-213)

    @Test
    func unstampedEstateIsRefusedWithoutRunningTheCapsule() async throws {
        let (kit, handle, storage) = try await makeEstate(stampedAt: nil, withOldRows: false)
        await #expect(throws: GLKMigrationCatalogError.migrationRequired(cause: .unstamped)) {
            try await GLKMigrationCatalog.upgrade(kit: kit, handle: handle, admission: mintSchemaUpgradeAdmission(), queue: makeInMemoryQueue(), now: testNow)
        }
        #expect(try await EstateFormatStore(storage: storage).readIfPresent() == nil)
        #expect(try await version(storage, pairs.vectorStore.to) == 0)
        #expect(try await version(storage, pairs.vectorStore.from) == 0)
    }

    // MARK: §6 Full chain from v1_0 ends at the current format

    #if GLK_MIGRATION_V1_0_TO_V1_1
    @Test
    func v1_0EstateRunsFullChainToCurrent() async throws {
        let (kit, handle, storage) = try await makeEstate(stampedAt: .v1_0)
        let prep = try await GLKMigrationCatalog.upgrade(kit: kit, handle: handle, admission: mintSchemaUpgradeAdmission(), queue: makeInMemoryQueue(), now: testNow)
        #expect(prep.format == .current)
        #expect(try await EstateFormatStore(storage: storage).readIfPresent() == .current)
        #expect(try await version(storage, pairs.vectorStore.to) >= 6)
        #expect(try await version(storage, pairs.representationClaims.to) >= 1)
    }
    #endif

    // MARK: §7 The pairs come from the SynapseKit constants and the new ids are the stores' ids

    @Test
    func pairsComeFromSynapseKitConstantsAndTargetTheDeclaredStoreIds() {
        #expect(pairs.vectorStore == StorageLedgerKitIDRename(from: "VectorKit", to: "SynapseKit"))
        #expect(pairs.representationClaims == StorageLedgerKitIDRename(from: "VectorKitClaims", to: "SynapseKitClaims"))
        // The ledger id a migrated estate carries is the id the store looks
        // its version up under. A later rename of the tier breaks this pin
        // on purpose: it needs its own capsule, not an edit to this one.
        #expect(VectorStore.schemaDeclaration.kitID == pairs.vectorStore.to)
        #expect(VectorRepresentationClaims.schemaDeclaration.kitID == pairs.representationClaims.to)
    }

}

#endif // GLK_MIGRATION_V1_4_TO_V1_5
