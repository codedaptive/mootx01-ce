#if GLK_MIGRATION_FLAT_LAYOUT_TO_CATALOG


import Foundation
import LocusKit
import PersistenceKit
import PersistenceKitSQLite
import SubstrateTypes
import Testing
@testable import GeniusLocusKit
@testable import GeniusLocusKitSchemaMigrations
import PersistenceKitSchemaMigrations

extension FlatLayoutMigrationTests {
    @Test("The proof accepts seeded-only content without changing the estate")
    func proofAcceptsSeededOnlyWithoutWrites() async throws {
        let configuration = try makeConfigurationDirectory()
        let record = defaultRecord(in: configuration)
        try await seedCatalogEstate(at: record)
        let before = try snapshot(configuration: configuration, record: record)
        let proof = await FlatLayoutMigration.proveSeededOnly(record: record, ownerIdentifier: "flat-layout-tests", now: fixedReferenceTime)
        #expect(proof == .seededOnly)
        try expectUnchanged(before, configuration: configuration, record: record)
    }

    @Test("The proof refuses an absent candidate without creating anything")
    func proofRefusesAbsentWithoutCreatingFiles() async throws {
        let configuration = try makeConfigurationDirectory()
        let record = defaultRecord(in: configuration)
        let before = try FileManager.default.contentsOfDirectory(atPath: configuration.path).sorted()
        let proof = await FlatLayoutMigration.proveSeededOnly(record: record, ownerIdentifier: "flat-layout-tests", now: fixedReferenceTime)
        guard case .refused(.unreadable) = proof else {
            Issue.record("expected unreadable refusal, got \(proof)")
            return
        }
        #expect(!FileManager.default.fileExists(atPath: record.directory.path))
        #expect(try FileManager.default.contentsOfDirectory(atPath: configuration.path).sorted() == before)
    }

    @Test("The proof refuses an empty candidate without creating sidecars")
    func proofRefusesEmptyWithoutCreatingSidecars() async throws {
        let configuration = try makeConfigurationDirectory()
        let record = defaultRecord(in: configuration)
        try FileManager.default.createDirectory(at: record.directory, withIntermediateDirectories: true)
        try Data().write(to: record.databaseURL)
        let before = try FileManager.default.contentsOfDirectory(atPath: record.directory.path).sorted()
        let proof = await FlatLayoutMigration.proveSeededOnly(record: record, ownerIdentifier: "flat-layout-tests", now: fixedReferenceTime)
        if case .refused(.unreadable) = proof {} else {
            Issue.record("expected unreadable refusal, got \(proof)")
        }
        #expect(try Data(contentsOf: record.databaseURL).isEmpty)
        #expect(try FileManager.default.contentsOfDirectory(atPath: record.directory.path).sorted() == before)
    }

    @Test("The proof refuses an off-recorded ciphertext candidate naming the path")
    func proofRefusesOffRecordedCiphertextNamingThePath() async throws {
        let configuration = try makeConfigurationDirectory()
        let record = defaultRecord(in: configuration)
        try EstateCatalog.writeManifest(EstateManifest(name: record.name, schemaVersion: 1, formatVersion: .current,
                                                       encryption: .off, created: "2026-09-08T00:00:00Z"), to: record)
        let bytes = Data(repeating: 0xA7, count: 4096)
        try bytes.write(to: record.databaseURL)
        let proof = await FlatLayoutMigration.proveSeededOnly(record: record, ownerIdentifier: "flat-layout-tests", now: fixedReferenceTime)
        guard case .refused(.unreadable(let text)) = proof else {
            Issue.record("expected unreadable refusal, got \(proof)")
            return
        }
        #expect(text.contains(record.databaseURL.path))
        #expect(text.contains("is not a plaintext SQLite file"))
        #expect(try Data(contentsOf: record.databaseURL) == bytes)
    }

    @Test("Proof and reclaim refuse an unrelated SQLite database without changing either layout")
    func proofAndReclaimRefuseForeignShapeWithoutWrites() async throws {
        let configuration = try makeConfigurationDirectory()
        let record = defaultRecord(in: configuration)
        try write([EstateCatalogNames.database, EstateCatalogNames.vectors], in: configuration)
        try FileManager.default.createDirectory(at: record.directory, withIntermediateDirectories: true)
        let storageConfiguration = EstateConfiguration(estateID: UUID(), backend: .sqlite(url: record.databaseURL))
        let storage = try SQLiteStorage(configuration: storageConfiguration)
        try await storage.open(schema: SchemaDeclaration(
            kitID: "ForeignShapeTest", version: 1,
            tables: [TableDeclaration(name: "unrelated", columns: [.text("id"), .text("value")], primaryKey: ["id"])]))
        _ = try await storage.rowStore.insert(table: "unrelated", values: ["id": .text("one"), "value": .text("foreign")])
        await storage.close()
        guard let admitted = try SQLiteStorage.admit(configuration: storageConfiguration) else {
            Issue.record("expected the unrelated SQLite database to be admitted")
            return
        }
        await admitted.close()
        let before = try snapshot(configuration: configuration, record: record)
        let proof = await FlatLayoutMigration.proveSeededOnly(record: record, ownerIdentifier: "flat-layout-tests", now: fixedReferenceTime)
        if case .refused(.unreadable) = proof {} else {
            Issue.record("expected unreadable refusal, got \(proof)")
        }
        try expectUnchanged(before, configuration: configuration, record: record)

        var relocations = 0
        let outcome = try await FlatLayoutMigration.reclaimDefaultSlot(
            configurationDirectory: configuration, record: record, admission: mintSchemaUpgradeAdmission(), ownerIdentifier: "flat-layout-tests", now: fixedReferenceTime
        ) { _, _ in relocations += 1; return false }
        if case .refused(let flat, let catalog, .unreadable) = outcome {
            #expect(flat == configuration.appendingPathComponent(EstateCatalogNames.database))
            #expect(catalog == record.databaseURL)
        } else {
            Issue.record("expected unreadable refusal, got \(outcome)")
        }
        #expect(relocations == 0)
        try expectUnchanged(before, configuration: configuration, record: record)
    }

    @Test("The proof refuses user content without changing the estate")
    func proofRefusesUserContentWithoutWrites() async throws {
        let configuration = try makeConfigurationDirectory()
        let record = defaultRecord(in: configuration)
        try await seedCatalogEstate(at: record) { kit, handle in
            _ = try await kit.captureBatch(handle, [CaptureFrame(
                content: "a note the user wrote", channel: .typed, room: "notes",
                latticeAnchor: .udc("000"), addedBy: "the-user", embeddingModelID: "test-model-v1")], now: Self.captureNow)
        }
        let before = try snapshot(configuration: configuration, record: record)
        let proof = await FlatLayoutMigration.proveSeededOnly(record: record, ownerIdentifier: "flat-layout-tests", now: fixedReferenceTime)
        guard case .refused(.userContent) = proof else {
            Issue.record("expected user-content refusal, got \(proof)")
            return
        }
        try expectUnchanged(before, configuration: configuration, record: record)
    }

    @Test("The proof refuses a rollback journal before opening the estate")
    func proofRefusesJournalWithoutWrites() async throws {
        let configuration = try makeConfigurationDirectory()
        let record = defaultRecord(in: configuration)
        try await seedCatalogEstate(at: record)
        let journal = URL(fileURLWithPath: record.databaseURL.path + "-journal")
        try Data("rollback journal fixture".utf8).write(to: journal)
        let before = try snapshot(configuration: configuration, record: record)
        let journalBytes = try Data(contentsOf: journal)
        let proof = await FlatLayoutMigration.proveSeededOnly(record: record, ownerIdentifier: "flat-layout-tests", now: fixedReferenceTime)
        guard case .refused(.unreadable) = proof else {
            Issue.record("expected unreadable refusal, got \(proof)")
            return
        }
        #expect(try Data(contentsOf: journal) == journalBytes)
        try expectUnchanged(before, configuration: configuration, record: record)
    }
}

#endif
