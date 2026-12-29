import Foundation
import GeniusLocusKitSchemaMigrations
import LocusKit
import PersistenceKit
import PersistenceKitSchemaMigrations
import PersistenceKitSQLite
import PersistenceKitInMemory
import PersistenceKitTestSupport
import Testing

@Suite("P14/P15 historical coordination migration", .serialized)
struct P14DerivationCoordinationMigrationTests {
    let now = Date(timeIntervalSince1970: 1_790_100_000)

    @Test func recordedCompositeLedger51UpgradesFrom1_13() async throws {
        let storage = try await historicalInMemory(compositeVersion: 51)
        try await fact("legacy", source: "", storage: storage)
        var migrationError: (any Error)?
        do {
            try await DerivationCoordinationMigration.run(storage: storage, admission: mintSchemaUpgradeAdmission(), now: now)
        } catch {
            migrationError = error
        }
        #expect(migrationError == nil, "Migration failed: \(String(describing: migrationError))")
        #expect(try await EstateFormatStore(storage: storage).readIfPresent() == .v1_14)
        #expect(try await storage.currentSchemaVersion(for: GeniusLocusKitSchema.kitID) == GeniusLocusKitSchema.version)
        let legacy = try await row("legacy", storage)
        #expect(legacy["subject"] == .text("kept"))
        #expect(legacy["derivation_result_id"] == nil || legacy["derivation_result_id"] == .null)
    }

    @Test func recordedCompositeLedgerLiveUpgradesFrom1_13() async throws {
        let storage = try await historicalInMemory(compositeVersion: GeniusLocusKitSchema.preP14EstateSchemaDeclaration.version)
        try await fact("legacy", source: "", storage: storage)
        var migrationError: (any Error)?
        do {
            try await DerivationCoordinationMigration.run(storage: storage, admission: mintSchemaUpgradeAdmission(), now: now)
        } catch {
            migrationError = error
        }
        #expect(migrationError == nil, "Migration failed: \(String(describing: migrationError))")
        #expect(try await EstateFormatStore(storage: storage).readIfPresent() == .v1_14)
        #expect(try await storage.currentSchemaVersion(for: GeniusLocusKitSchema.kitID) == GeniusLocusKitSchema.version)
        let legacy = try await row("legacy", storage)
        #expect(legacy["subject"] == .text("kept"))
        #expect(legacy["derivation_result_id"] == nil || legacy["derivation_result_id"] == .null)
    }

    @Test func recordedCompositeLedgerAbsentRefusesFrom1_13() async throws {
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let old = GeniusLocusKitSchema.preP14EstateSchemaDeclaration
        let locus = LocusKitSchema.schema
        let names = Set(locus.tables.map(\.name))
        try await storage.open(schema: SchemaDeclaration(kitID: locus.kitID, version: 20,
            tables: old.tables.filter { names.contains($0.name) }, indices: locus.indices))
        let owned = names.union(EstateFormatStore.schemaDeclaration.tables.map(\.name))
        try await storage.open(schema: SchemaDeclaration(kitID: "Probe1_13CompositeTables", version: 1,
            tables: old.tables.filter { !owned.contains($0.name) },
            indices: old.indices.filter { !owned.contains($0.table) }))
        try await EstateFormatStore(storage: storage).stamp(.v1_13, now: now)
        #expect(try await storage.currentSchemaVersion(for: GeniusLocusKitSchema.kitID) == 0)
        var migrationError: (any Error)?
        do {
            try await DerivationCoordinationMigration.run(storage: storage, admission: mintSchemaUpgradeAdmission(), now: now)
        } catch {
            migrationError = error
        }
        let error = try #require(migrationError)
        #expect(String(describing: error).contains("frozen schema requires migration"),
            "Unexpected error: \(String(describing: error))")
        #expect(try await EstateFormatStore(storage: storage).readIfPresent() == .v1_13)
    }

    @Test("a LocusKit layout below v20 is refused without a climb or a stamp", arguments: [
        (stored: 10, refused: true, reached: 10, stamp: EstateFormatVersion.v1_13),
        (stored: 19, refused: true, reached: 19, stamp: EstateFormatVersion.v1_13),
        (stored: 20, refused: false, reached: 21, stamp: EstateFormatVersion.v1_14),
    ])
    func locusLayoutFloor(_ row: (stored: Int, refused: Bool, reached: Int, stamp: EstateFormatVersion)) async throws {
        let storage = try await historicalInMemory(
            compositeVersion: GeniusLocusKitSchema.preP14EstateSchemaDeclaration.version, locusVersion: row.stored)
        var refused = false
        do {
            try await DerivationCoordinationMigration.run(storage: storage, admission: mintSchemaUpgradeAdmission(), now: now)
        } catch let DerivationCoordinationMigration.Error.unsupportedFormat(found) {
            #expect(found == .v1_13)
            refused = true
        }
        #expect(refused == row.refused)
        #expect(try await storage.currentSchemaVersion(for: LocusKitSchema.kitID) == row.reached)
        #expect(try await EstateFormatStore(storage: storage).readIfPresent() == row.stamp)
    }

    @Test("old layouts exclude future columns and coordination tables")
    func historicalLayoutsStayFrozen() {
        for schema in [GeniusLocusKitSchema.preP03EstateSchemaDeclaration,
                       GeniusLocusKitSchema.preP06EstateSchemaDeclaration,
                       GeniusLocusKitSchema.preP11EstateSchemaDeclaration,
                       GeniusLocusKitSchema.preP14EstateSchemaDeclaration] {
            #expect(!schema.tables.contains { $0.name == "derivation_work_claims" || $0.name == "model_provider_registrations" })
            #expect(!schema.tables.first { $0.name == "kg_facts" }!.columns.contains { $0.name == "derivation_result_id" })
            #expect(!schema.tables.first { $0.name == "kg_facts" }!.columns.contains { $0.name == "template_bitmap" })
            let runtime = GeniusLocusKitSchema.historicalMigrationDeclaration(schema)
            #expect(runtime.version == schema.version && runtime.kitID == schema.kitID)
            #expect(!runtime.tables.contains { $0.name == "kg_facts" })
            #expect(!runtime.indices.contains { $0.table == "kg_facts" })
        }
    }
}
