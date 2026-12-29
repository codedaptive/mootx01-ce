import FactExtractionKit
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
struct StepAdmissionRefusalTests {
    enum Entry: CaseIterable {
        case canonical, quality, spelling, template, recall
    }

    @Test(arguments: Entry.allCases)
    func stepEntriesRefuseWithoutAdmission(entry: Entry) async throws {
        let url = TestScratch.directory.appendingPathComponent("step-refusal-\(UUID().uuidString).sqlite")
        let storage = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .sqlite(url: url, busyTimeout: 5)))
        let now = Date(timeIntervalSince1970: 1_800_000_000)
        let owner = OwnerCredentials(ownerIdentifier: "step-refusal")
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: now)
        let kit = GeniusLocusKit()
        let handle = try await kit.open(storage: storage, owner: owner,
                                        identityKeyStore: InMemoryEstateIdentityKeyStore(), now: now)
        let templates = URL(fileURLWithPath: #filePath).deletingLastPathComponent()
            .deletingLastPathComponent().deletingLastPathComponent().deletingLastPathComponent()
            .deletingLastPathComponent().appendingPathComponent("FactExtractionKit/Tests/Conformance/template_projection_v2_templates")
        let library = try FactTemplateLibrary(directory: templates, digest: "template-projection-v2")
        let wal = URL(fileURLWithPath: url.path + "-wal")
        let databaseBefore = try Data(contentsOf: url)
        let walBefore = try Data(contentsOf: wal)

        await #expect(throws: SchemaUpgradeNotAdmitted.self) {
            switch entry {
            case .canonical:
                _ = try await GLKMigrationCatalog.convergeCanonicalPayloads(kit: kit, handle: handle, admission: nil)
            case .quality:
                _ = try await GLKMigrationCatalog.backfillDerivationQualityRanks(kit: kit, handle: handle, admission: nil)
            case .spelling:
                _ = try await GLKMigrationCatalog.normalizeDerivationOutcomeSpellings(kit: kit, handle: handle, admission: nil)
            case .template:
                _ = try await GLKMigrationCatalog.reprojectTemplateFacts(kit: kit, handle: handle, admission: nil, library: library)
            case .recall:
                _ = try await RecallTimeConvergence.run(storage: storage, admission: nil)
            }
        }
        #expect(try Data(contentsOf: url) == databaseBefore)
        #expect(try Data(contentsOf: wal) == walBefore)
        try await kit.close(handle)
        await storage.close()
    }
}
