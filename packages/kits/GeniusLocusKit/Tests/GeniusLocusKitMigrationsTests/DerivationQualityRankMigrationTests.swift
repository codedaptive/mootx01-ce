import Foundation
import GeniusLocusKitSchemaMigrations
import LocusKit
import PersistenceKit
import PersistenceKitSchemaMigrations
import PersistenceKitInMemory
import PersistenceKitSQLite
import Testing

/// The 1.15 → 1.16 derivation quality rank capsule and the rank backfill
/// upgrade step. Rust twin:
/// `rust/schema-migrations/tests/derivation_quality_rank_migration_tests.rs`.
@Suite("1.15 → 1.16 derivation quality rank migration and backfill", .serialized)
struct DerivationQualityRankMigrationTests {
    let now = Date(timeIntervalSince1970: 1_790_300_000)

    @Test("the frozen 1.15 composite is the current one without the rank, at LocusKit v22 and derivations v1")
    func frozenComposite() {
        let frozen = GeniusLocusKitSchema.preQualityRankEstateSchemaDeclaration
        #expect(frozen.version == 54)
        #expect(!frozen.tables.first { $0.name == "derivation_results" }!.columns.contains { $0.name == "quality_rank" })
        #expect(GeniusLocusKitSchema.replicationDeclaration.tables.first { $0.name == "derivation_results" }!
            .columns.contains { $0.name == "quality_rank" })
        #expect(EstateFormatVersion.current == EstateFormatVersion(major: 1, minor: 19))
    }

    @Test("a format 1.15 estate gains the rank column, NULL on every result, and stamps 1.16 once")
    func upgradesOnce() async throws {
        let directory = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString)
        try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: directory) }
        let url = directory.appendingPathComponent("estate.sqlite")
        let old = try await historical(url, stamp: .v1_15)
        let before = try await legacy(old)
        #expect(before["quality_rank"] == nil)
        try await DerivationQualityRankMigration.run(storage: old, admission: mintSchemaUpgradeAdmission(), now: now)
        await old.close()
        // A fresh storage reads the upgraded file past the present-read cache.
        let storage = try SQLiteStorage(configuration: EstateConfiguration(estateID: UUID(),
            backend: .sqlite(url: url, busyTimeout: 5)))
        try await GeniusLocusKitSchema.openEstateLayout(on: storage)
        let after = try await legacy(storage)
        #expect(after["quality_rank"] == nil || after["quality_rank"] == .null)
        for (key, value) in before.values { #expect(after[key] == value, "\(key)") }
        #expect(try await storage.currentSchemaVersion(for: DerivationStore.schemaDeclaration.kitID) == 2)
        #expect(try await storage.currentSchemaVersion(for: GeniusLocusKitSchema.kitID) == GeniusLocusKitSchema.version)
        #expect(try await EstateFormatStore(storage: storage).readIfPresent() == .v1_16)
        try await DerivationQualityRankMigration.run(storage: storage, admission: mintSchemaUpgradeAdmission(), now: now.addingTimeInterval(1))
        #expect(try await storage.rowStore.count(table: "derivation_results", where: nil) == 1)
        #expect(try await EstateFormatStore(storage: storage).readIfPresent() == .v1_16)
        await storage.close()
    }

    @Test("any other stamp is refused without change")
    func refusesOtherStamps() async throws {
        let directory = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString)
        try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: directory) }
        let storage = try await historical(directory.appendingPathComponent("estate.sqlite"), stamp: .v1_14)
        await #expect(throws: DerivationQualityRankMigration.Error.self) {
            try await DerivationQualityRankMigration.run(storage: storage, admission: mintSchemaUpgradeAdmission(), now: now)
        }
        #expect(try await legacy(storage)["quality_rank"] == nil)
        #expect(try await storage.currentSchemaVersion(for: DerivationStore.schemaDeclaration.kitID) == 1)
        #expect(try await EstateFormatStore(storage: storage).readIfPresent() == .v1_14)
        await storage.close()
    }
}
