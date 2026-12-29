import Foundation
import GeniusLocusKitTestSupport
import GeniusLocusKitSchemaMigrations
import LocusKit
import LocusKitSchemaMigrations
import PersistenceKit
import PersistenceKitSchemaMigrations
import PersistenceKitSQLite
import PersistenceKitInMemory
import PersistenceKitTestSupport
import Testing

// P14DerivationCoordinationMigrationTests: a schema 47, format 1.10 estate prepared offline in the
// order `mootx01 upgrade` uses: LocusKit's schema routine first, then the kit open and the GLK chain.

extension P14DerivationCoordinationMigrationTests {
    @Test("schema 47 and format 1.10 prepare offline after LocusKit's schema upgrade")
    func schema47PreparesAfterLocusKitSchemaUpgrade() async throws {
        guard let floor = GLKMigrationCatalog.compiledFloor, floor <= .v1_10 else { return }
        let directory = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString)
        try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: directory) }
        let url = directory.appendingPathComponent("estate.sqlite")
        let owner = OwnerCredentials(ownerIdentifier: "old47-offline-upgrade")
        let estateID = UUID()
        let configuration = EstateConfiguration(estateID: estateID, backend: .sqlite(url: url, busyTimeout: 5))
        let oldStorage = try SQLiteStorage(configuration: configuration)
        let frozen = GeniusLocusKitSchema.preP03EstateSchemaDeclaration
        let locusNames = Set(LocusKitSchema.schema.tables.map(\.name))
        try await openHistoricalLayout(SchemaDeclaration(kitID: frozen.kitID, version: 47,
            tables: frozen.tables, indices: frozen.indices), locusVersion: 20, on: oldStorage)
        let seed = InMemoryStorage(configuration: EstateConfiguration(estateID: estateID, backend: .inMemory))
        _ = try await LocusKit.Estate.create(storage: seed, owner: owner, now: now)
        for table in frozen.tables where locusNames.contains(table.name) {
            for row in try await seed.rowStore.query(table: table.name, where: nil, orderBy: [], limit: nil, offset: nil) {
                let columns = Set(table.columns.map(\.name))
                _ = try await oldStorage.rowStore.insert(table: table.name, values: row.values.filter { columns.contains($0.key) })
            }
        }
        await seed.close()
        try await fact("old47-unbound", source: "", storage: oldStorage)
        let before = try await row("old47-unbound", oldStorage)
        #expect(before["derivation_result_id"] == nil)
        #expect(try await oldStorage.currentSchemaVersion(for: GeniusLocusKitSchema.kitID) == 47)
        try await EstateFormatStore(storage: oldStorage).stamp(.v1_10, now: now)
        await oldStorage.close()

        let storage = try SQLiteStorage(configuration: configuration)
        let locus = try await upgradeLocusKitSchema(storage: storage, admission: mintSchemaUpgradeAdmission(),
            resolveForeignKey: UnreachableForeignKeyResolver(), through: LocusKitSchema.version)
        #expect(locus.storedVersion == 20)
        #expect(locus.reachedVersion == 25)
        let kit = GeniusLocusKit()
        let handle = try await kit.open(storage: storage, owner: owner, identityKeyStore: InMemoryEstateIdentityKeyStore(), now: now)
        #expect(try await storage.currentSchemaVersion(for: LocusKitSchema.kitID) == LocusKitSchema.version)
        let result = try await GLKMigrationCatalog.upgrade(kit: kit, handle: handle, admission: mintSchemaUpgradeAdmission(), queue: makeInMemoryQueue(), now: now)
        #expect(result.format == .current && result.migrated)
        #expect(try await storage.currentSchemaVersion(for: GeniusLocusKitSchema.kitID) == GeniusLocusKitSchema.version)
        let after = try await row("old47-unbound", storage)
        #expect(after["derivation_result_id"] == .null)
        for (key, value) in before.values { #expect(after[key] == value) }
        for table in GeniusLocusKitSchema.replicationDeclaration.tables {
            _ = try await storage.rowStore.count(table: table.name, where: nil)
        }
        let retry = try await GLKMigrationCatalog.upgrade(kit: kit, handle: handle,
            admission: mintSchemaUpgradeAdmission(), queue: makeInMemoryQueue(), now: now.addingTimeInterval(1))
        #expect(retry.format == .current && !retry.migrated)
        try await kit.close(handle)
        await storage.close()
        let reopened = try SQLiteStorage(configuration: configuration)
        try await GeniusLocusKitSchema.openEstateLayout(on: reopened)
        #expect(try await row("old47-unbound", reopened)["derivation_result_id"] == .null)
        await reopened.close()
    }
}
