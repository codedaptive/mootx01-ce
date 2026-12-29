#if GLK_MIGRATION_V1_0_TO_V1_1

import Testing
import Foundation
import GeniusLocusKitTestSupport
import CorpusKit
import CorpusKitProviders
import LocusKit
import PersistenceKit
import PersistenceKitSchemaMigrations
import PersistenceKitSQLite
import SynapseKit
import EngramLib
import SubstrateTypes
@testable import GeniusLocusKitSchemaMigrations
import SQLCipher
@testable import GeniusLocusKit

// SharedContentMigrationTests: frozen control on a genuine 1.0 estate keeps the removed-source
// owner's table empty on the same storage and after a reopen.

extension SharedContentMigrationTests {
    /// Frozen control on a genuine 1.0 estate. The actual `prepare` runs the full
    /// compiled chain to the current format; the frozen wire then keeps the owner's
    /// table empty at ledger version 1, leaves the composite ledger unchanged, and
    /// keeps the table out of the composite declaration, on the same storage and
    /// after a reopen.
    @Test func removed_source_retirement_frozen_same_storage_and_reopen() async throws {
        let (kit, handle, storage, drawerIDs, url) = try await makeLegacyEstate(
            drawerContents: ["Frozen control drawer one.", "Frozen control drawer two."])
        defer { try? FileManager.default.removeItem(at: url) }
        let removed = RemovedSourceStore(storage: storage)
        try await removed.markRemoved(drawerIDs[0], now: now)
        try await EstateFormatStore(storage: storage).stamp(.v1_0, now: now)

        let preparation = try await GLKMigrationCatalog.upgrade(
            kit: kit, handle: handle, admission: mintSchemaUpgradeAdmission(), queue: makeInMemoryQueue(), now: now)
        #expect(preparation.format == .current)
        #expect(try await EstateFormatStore(storage: storage).readIfPresent() == .current)
        #expect(try await storage.currentSchemaVersion(for: GeniusLocusKitSchema.kitID)
            == GeniusLocusKitSchema.version)
        let compositeVersion = try await storage.currentSchemaVersion(for: GeniusLocusKitSchema.kitID)

        try await kit.wireGLKSubstores(
            for: handle, backingStorage: storage, embeddingModels: [.deterministic], frozen: true, now: now)
        try await expectFrozenRetirementRetained(storage, compositeVersion: compositeVersion)
        try await kit.close(handle)
        await storage.close()

        let reopenedStorage = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .sqlite(url: url, busyTimeout: 5.0)))
        let reopenedKit = GeniusLocusKit()
        let reopenedHandle = try await reopenedKit.open(
            storage: reopenedStorage, owner: OwnerCredentials(ownerIdentifier: "scm-owner"),
            identityKeyStore: InMemoryEstateIdentityKeyStore(), frozen: true, now: now)
        try await reopenedKit.wireGLKSubstores(
            for: reopenedHandle, backingStorage: reopenedStorage,
            embeddingModels: [.deterministic], frozen: true, now: now)
        try await expectFrozenRetirementRetained(reopenedStorage, compositeVersion: compositeVersion)
        try await reopenedKit.close(reopenedHandle)
        await reopenedStorage.close()
    }
}

#endif
