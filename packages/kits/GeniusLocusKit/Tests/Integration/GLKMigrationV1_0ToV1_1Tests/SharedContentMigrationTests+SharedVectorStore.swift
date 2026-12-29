#if GLK_MIGRATION_V1_0_TO_V1_1

import Testing
import Foundation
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

// SharedContentMigrationTests: legacyDerivedCleared runs on the storage's shared VectorStore.

extension SharedContentMigrationTests {
    // MARK: - One VectorStore per storage (SYNAPSEKIT_SPEC § 11)

    /// The `legacyDerivedCleared` deletes run on the estate storage's shared
    /// VectorStore. A live store on that storage opened with a different
    /// sidecar makes the lookup refuse, so the step stops before deleting
    /// anything; a store constructed directly would not see the held one and
    /// the migration would run through. With the matching sidecar the held
    /// store is the store the migration used: the lookup afterwards returns
    /// that same instance.
    @Test func legacyDerivedClearedUsesTheStoragesSharedVectorStore() async throws {
        let (kit, handle, storage, _, url) = try await makeLegacyEstate(
            drawerContents: ["Shared store drawer one.", "Shared store drawer two."])
        defer { try? FileManager.default.removeItem(at: url) }
        let keyed = try #require(storage as? any Storage & AnyObject)
        let vectorsBefore = try await storage.rowStore.count(table: "vectors", where: nil)

        let otherSidecar = TestScratch.directory
            .appendingPathComponent("glk-scm-other-\(UUID().uuidString).vec")
        do {
            let mismatched = try VectorStore.shared(for: keyed, sidecarURL: otherSidecar)
            do {
                _ = try await kit.runSharedContentMigration(handle: handle, admission: mintSchemaUpgradeAdmission(), now: now)
                Issue.record("the migration must refuse a storage whose live store has another sidecar")
            } catch let SharedContentMigrationError.storageFailure(state, reason) {
                #expect(state == .legacyInventoryCaptured)
                #expect(reason.contains("shared VectorStore lookup"))
            }
            #expect(try await storage.rowStore.count(table: "vectors", where: nil) == vectorsBefore,
                    "the refused lookup deleted nothing")
            withExtendedLifetime(mismatched) {}
        }

        let sidecar = VectorStore.defaultSidecarURL(for: storage)
        let held = try VectorStore.shared(for: keyed, sidecarURL: sidecar)
        let report = try await kit.runSharedContentMigration(handle: handle, admission: mintSchemaUpgradeAdmission(), now: now)
        #expect(report.state == .reclaimPending)
        #expect(try VectorStore.shared(for: keyed, sidecarURL: sidecar) === held,
                "one storage, one store: the lookup after the migration returns the held instance")
    }
}

#endif
