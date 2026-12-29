import CorpusKit
import Foundation
import GeniusLocusKit
import GeniusLocusKitSchemaMigrations
import GeniusLocusKitTestSupport
import LocusKit
import PersistenceKit
import PersistenceKitSchemaMigrations
import PersistenceKitSQLite
import Testing

@Suite(.scratchDirectory)
struct CorpusAttachedUpgradeTests {
    @Test func corpusAttached15ReachesCurrentThroughContinueUpgrade() async throws {
        let now = Date(timeIntervalSince1970: 1_700_000_000)
        let url = TestScratch.directory.appendingPathComponent("attached-\(UUID()).sqlite")
        let storage = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .sqlite(url: url, busyTimeout: 5)))
        let owner = OwnerCredentials(ownerIdentifier: "attached-upgrade")
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: now)
        try await EstateFormatStore(storage: storage).stamp(.v1_10, now: now)
        let kit = GeniusLocusKit()
        let handle = try await kit.open(storage: storage, owner: owner,
                                        identityKeyStore: InMemoryEstateIdentityKeyStore(), now: now)
        let components = CorpusSchemaProfile.attachedComponentDeclarations
        try await storage.migrate(to: SchemaDeclaration(
            kitID: "CorpusKitAttached", version: 15,
            tables: components.flatMap(\.tables).filter { $0.name != "corpus_provider_basis_meta" },
            indices: components.flatMap(\.indices).filter { $0.name != "idx_corpus_index_state_shared_rows_retained" }))
        #expect(try await storage.currentSchemaVersion(for: "CorpusKitAttached") == 15)
        let token = mintSchemaUpgradeAdmission()
        let admitted = try await GLKMigrationCatalog.upgradeStorage(storage, admission: token)
        do {
            _ = try await GLKMigrationCatalog.continueUpgrade(
                admitted, kit: kit, handle: handle, admission: token, queue: makeInMemoryQueue(), now: now)
        } catch {
            Issue.record("continueUpgrade failed: \(error)")
        }
        for (kitID, version) in [
            ("CorpusKitIndexState", 5), ("CorpusKitProviderCoverage", 1), ("CorpusKitProviderConfiguration", 1),
            ("InvertedIndexStore", 1), ("CorpusKitBasis", 5), ("CorpusKitCounts", 4), ("CorpusKitAttached", 17),
        ] {
            #expect(try await storage.currentSchemaVersion(for: kitID) == version, "\(kitID)")
        }
        try await kit.close(handle)
    }
}
