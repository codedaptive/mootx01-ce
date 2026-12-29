#if GLK_MIGRATION_V1_0_TO_V1_1
import Foundation
import GeniusLocusKit
@testable import GeniusLocusKitSchemaMigrations
import GeniusLocusKitTestSupport
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSchemaMigrations
import Testing

struct SharedContentReclaimAdmissionTests {
    @Test func completeSharedContentReclaimRequiresAdmissionAndSkipsNonpending() async throws {
        let storage = MigrationRecordingStorage(InMemoryStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .inMemory)))
        let owner = OwnerCredentials(ownerIdentifier: "reclaim-admission")
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: fixedNow)
        let kit = GeniusLocusKit()
        let handle = try await kit.open(storage: storage, owner: owner, now: fixedNow)
        try await storage.migrate(to: SharedContentMigrationStore.schemaDeclaration)
        try await SharedContentMigrationStore(storage: storage).save(SharedContentMigrationRecord(
            state: .complete, detectedLayout: "current", legacyChunkIDs: [], legacyVectorKeys: [],
            protectedBaseline: [:], rebuiltContentCount: 0), now: fixedNow)
        storage.reset()
        await #expect(throws: SchemaUpgradeNotAdmitted.self) {
            try await kit.completeSharedContentReclaim(handle: handle, admission: nil, now: fixedNow)
        }
        #expect(storage.calls.isEmpty)
        #expect(try await kit.completeSharedContentReclaim(
            handle: handle, admission: mintSchemaUpgradeAdmission(), now: fixedNow) == nil)
        #expect(storage.calls.contains("query:glk_shared_content_migration"))
        #expect(storage.calls.allSatisfy { ["currentSchemaVersion:GLKSharedContentMigration",
                                             "openExisting:GLKSharedContentMigration", "rowStore",
                                             "query:glk_shared_content_migration"].contains($0) })
        try await kit.close(handle)
    }
}
#endif
