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

// SharedContentMigrationTests: a resume whose removed-source owner attachment fails stops before
// any phase advances, and the retry completes.

extension SharedContentMigrationTests {
    /// A resume whose owner attachment fails stops before any phase advances: the
    /// owner's table and rows stay, the phase stays legacyDerivedCleared, and the
    /// chunks are not dropped. With the owner ledger restored, the retry completes.
    @Test func removed_source_retirement_attachment_failure_retries_without_phase_advance() async throws {
        let contents = ["Attachment drawer one.", "Attachment drawer two.", "Attachment drawer three."]
        let (kit, handle, storage, drawerIDs, url) = try await makeLegacyEstate(drawerContents: contents)
        defer { try? FileManager.default.removeItem(at: url) }
        let owner = RemovedSourceStore.schemaDeclaration
        let removed = RemovedSourceStore(storage: storage)
        try await removed.markRemoved(drawerIDs[0], now: now)

        await kit._setSharedContentFault(.legacyDerivedCleared)
        await #expect(throws: SharedContentMigrationError.self) {
            try await kit.runSharedContentMigration(
                handle: handle, admission: mintSchemaUpgradeAdmission(), now: now, embeddingModels: [.deterministic])
        }
        await kit._setSharedContentFault(nil)
        #expect(try await kit.sharedContentMigrationState(handle: handle) == .legacyDerivedCleared)
        try #require(try await storage.tableExists("removed_sources"))
        let rowsBefore = try await storage.rowStore.count(table: "removed_sources", where: nil)

        // Move the owner's ledger row under a TEST-only id, so the owner's
        // declaration can no longer attach to its existing table.
        let movedID = "TEST-removed-sources-moved-away"
        #expect(try await storage.renameSchemaKit(from: owner.kitID, to: movedID)
            == .renamed(version: owner.version))

        do {
            _ = try await kit.runSharedContentMigration(
                handle: handle, admission: mintSchemaUpgradeAdmission(), now: now, embeddingModels: [.deterministic])
            Issue.record("resume must refuse while the owner ledger is moved away")
        } catch let SharedContentMigrationError.storageFailure(state, _) {
            #expect(state == .legacyDerivedCleared)
        } catch {
            Issue.record("expected storageFailure from the owner attachment, got \(error)")
        }
        try #require(try await storage.tableExists("removed_sources"))
        #expect(try await storage.rowStore.count(table: "removed_sources", where: nil) == rowsBefore)
        #expect(try await kit.sharedContentMigrationState(handle: handle) == .legacyDerivedCleared)
        try #require(try await storage.tableExists("chunks"))
        #expect(try await storage.rowStore.count(table: "chunks", where: nil) == contents.count)

        #expect(try await storage.renameSchemaKit(from: movedID, to: owner.kitID)
            == .renamed(version: owner.version))
        let retried = try await kit.runSharedContentMigration(
            handle: handle, admission: mintSchemaUpgradeAdmission(), now: now, embeddingModels: [.deterministic])
        #expect(retried.state == .reclaimPending)
        #expect(try await storage.currentSchemaVersion(for: owner.kitID) == owner.version)
        #expect(try await storage.tableExists("removed_sources"))
        #expect(try await removed.removedIDs().isEmpty)
        try await kit.close(handle)
        await storage.close()
    }
}

#endif
