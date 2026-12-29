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
    @Test("Refusing user content leaves both layouts byte-identical")
    func reclaimRefusalDoesNotWriteEitherLayout() async throws {
        let configuration = try makeConfigurationDirectory()
        let record = defaultRecord(in: configuration)
        try write([EstateCatalogNames.database, EstateCatalogNames.vectors], in: configuration)
        try await seedCatalogEstate(at: record) { kit, handle in
            _ = try await kit.captureBatch(handle, [CaptureFrame(
                content: "a note the user wrote", channel: .typed, room: "notes",
                latticeAnchor: .udc("000"), addedBy: "the-user", embeddingModelID: "test-model-v1")], now: Self.captureNow)
        }
        let before = try snapshot(configuration: configuration, record: record)
        var relocations = 0
        let outcome = try await FlatLayoutMigration.reclaimDefaultSlot(
            configurationDirectory: configuration, record: record, admission: mintSchemaUpgradeAdmission(), ownerIdentifier: "flat-layout-tests", now: fixedReferenceTime
        ) { _, _ in relocations += 1; return false }
        guard case .refused(_, _, .userContent) = outcome else {
            Issue.record("expected user-content refusal, got \(outcome)")
            return
        }
        #expect(relocations == 0)
        try expectUnchanged(before, configuration: configuration, record: record)
    }

    @Test("A catalog estate holding only the seeded charter hints is retired, key and all, and the flat estate moves in")
    func reclaimRetiresACharterOnlyCatalogEstate() async throws {
        let configuration = try makeConfigurationDirectory()
        let record = defaultRecord(in: configuration)
        try write([EstateCatalogNames.database, EstateCatalogNames.vectors], in: configuration)
        try await seedCatalogEstate(at: record)
        #expect(try FlatLayoutMigration.run(configurationDirectory: configuration, into: record, admission: mintSchemaUpgradeAdmission())
                == .refused(flat: configuration.appendingPathComponent(EstateCatalogNames.database, isDirectory: false),
                            catalog: record.databaseURL),
                "the synchronous move never resolves a both-present slot")

        var relocations = 0
        let outcome = try await FlatLayoutMigration.reclaimDefaultSlot(
            configurationDirectory: configuration, record: record, admission: mintSchemaUpgradeAdmission(), ownerIdentifier: "flat-layout-tests", now: fixedReferenceTime
        ) { _, _ in relocations += 1; return false }
        guard case .reclaimed(let retired, let moved) = outcome else {
            Issue.record("expected .reclaimed, got \(outcome)")
            return
        }
        #expect(retired.contains(EstateCatalogNames.database))
        #expect(Set(moved) == [EstateCatalogNames.vectors, EstateCatalogNames.database])
        #expect(relocations == 1, "the flat estate's key is relocated after the catalog estate's key is disposed")
        #expect(try Data(contentsOf: record.databaseURL) == Data(EstateCatalogNames.database.utf8))
        #expect(exists(EstateCatalogNames.vectors, in: record.directory))
        #expect(!exists(EstateCatalogNames.database, in: configuration))
        #expect(!FlatLayoutMigration.pending(configurationDirectory: configuration, record: record))
    }

    @Test("A candidate key disposal failure stops before the flat estate moves")
    func reclaimStopsBeforeTheMoveWhenTheCandidateKeyStays() async throws {
        struct KeyFailure: Error {}
        let configuration = try makeConfigurationDirectory()
        let record = defaultRecord(in: configuration)
        try write(["estate.sqlite", "estate.vectors.vec"], in: configuration)
        try await seedCatalogEstate(at: record)
        var relocations = 0
        await #expect(throws: KeyFailure.self) {
            try await FlatLayoutMigration.reclaimDefaultSlot(
                configurationDirectory: configuration, record: record, admission: mintSchemaUpgradeAdmission(),
                ownerIdentifier: "flat-layout-tests", now: fixedReferenceTime,
                relocateKey: { _, _ in relocations += 1; return false },
                disposeKey: { _ in [KeyFailure()] })
        }
        #expect(relocations == 0)
        #expect(try Data(contentsOf: configuration.appendingPathComponent("estate.sqlite")) == Data("estate.sqlite".utf8))
        #expect(try Data(contentsOf: configuration.appendingPathComponent("estate.vectors.vec")) == Data("estate.vectors.vec".utf8))
        #expect(!FileManager.default.fileExists(atPath: record.databaseURL.path))
    }

    @Test("One drawer the product did not seed keeps the refusal and nothing is touched")
    func reclaimRefusesUserContent() async throws {
        let configuration = try makeConfigurationDirectory()
        let record = defaultRecord(in: configuration)
        try write([EstateCatalogNames.database, EstateCatalogNames.vectors], in: configuration)
        try await seedCatalogEstate(at: record) { kit, handle in
            _ = try await kit.captureBatch(handle, [CaptureFrame(
                content: "a note the user wrote", channel: .typed, room: "notes",
                latticeAnchor: .udc("000"), addedBy: "the-user", embeddingModelID: "test-model-v1")], now: Self.captureNow)
        }

        var relocations = 0
        let outcome = try await FlatLayoutMigration.reclaimDefaultSlot(
            configurationDirectory: configuration, record: record, admission: mintSchemaUpgradeAdmission(), ownerIdentifier: "flat-layout-tests", now: fixedReferenceTime
        ) { _, _ in relocations += 1; return false }
        guard case .refused(let flat, let catalog, let reason) = outcome else {
            Issue.record("expected .refused, got \(outcome)")
            return
        }
        #expect(flat == configuration.appendingPathComponent(EstateCatalogNames.database, isDirectory: false))
        #expect(catalog == record.databaseURL)
        guard case .userContent = reason else { Issue.record("expected a user-content refusal, got \(reason)"); return }
        #expect(relocations == 0)
        let storage = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .sqlite(url: record.databaseURL)))
        let estate = try await LocusKit.Estate.open(
            storage: storage, owner: OwnerCredentials(ownerIdentifier: "flat-layout-tests"),
            identityKeyStore: InMemoryEstateIdentityKeyStore(), now: fixedReferenceTime)
        let drawers = try await estate.allDrawers()
        try await estate.close()
        await storage.close()
        #expect(drawers.count == LocusKit.defaultWings.count + 1)
        #expect(drawers.contains { $0.addedBy == "the-user" }, "the catalog estate is untouched")
        #expect(exists(EstateCatalogNames.database, in: configuration))
        #expect(exists(EstateCatalogNames.vectors, in: configuration))
        #expect(!exists(EstateCatalogNames.vectors, in: record.directory))
    }

    @Test("A catalog estate that cannot be opened is a refusal, never a retirement")
    func reclaimRefusesAnUnreadableCatalogEstate() async throws {
        let configuration = try makeConfigurationDirectory()
        let record = defaultRecord(in: configuration)
        try write([EstateCatalogNames.database], in: configuration)
        try write([EstateCatalogNames.database], in: record.directory)
        let outcome = try await FlatLayoutMigration.reclaimDefaultSlot(
            configurationDirectory: configuration, record: record, admission: mintSchemaUpgradeAdmission(), ownerIdentifier: "flat-layout-tests", now: fixedReferenceTime
        ) { _, _ in false }
        guard case .refused(_, _, let reason) = outcome, case .unreadable = reason else {
            Issue.record("expected an unreadable refusal, got \(outcome)")
            return
        }
        #expect(try Data(contentsOf: record.databaseURL) == Data(EstateCatalogNames.database.utf8))
        #expect(exists(EstateCatalogNames.database, in: configuration))
    }
}

#endif
