import Foundation
import GeniusLocusKitSchemaMigrations
import LocusKit
import PersistenceKit
import PersistenceKitSchemaMigrations
import PersistenceKitSQLite
import Testing

/// The 1.14 → 1.15 template-mask capsule (ADR-037). Rust twin:
/// `rust/schema-migrations/tests/template_mask_migration_tests.rs`.
@Suite("1.14 → 1.15 template mask migration", .serialized)
struct TemplateMaskMigrationTests {
    private let now = Date(timeIntervalSince1970: 1_790_200_000)

    private func historical(
        _ url: URL, stamp: EstateFormatVersion, locusVersion: Int = 21
    ) async throws -> SQLiteStorage {
        let storage = try SQLiteStorage(configuration: EstateConfiguration(estateID: UUID(),
            backend: .sqlite(url: url, busyTimeout: 5)))
        let frozen = GeniusLocusKitSchema.preTemplateMaskEstateSchemaDeclaration
        try await openHistoricalLayout(frozen, locusVersion: locusVersion, on: storage)
        try await EstateFormatStore(storage: storage).stamp(stamp, now: now)
        let table = try #require(frozen.tables.first { $0.name == "kg_facts" })
        var values: [String: TypedValue] = [:]
        for column in table.columns {
            if column.nullable { values[column.name] = .null }
            else if let value = column.defaultValue { values[column.name] = value }
            else {
                switch column.type {
                case .text: values[column.name] = .text("")
                case .int: values[column.name] = .int(0)
                case .bitmap: values[column.name] = .bitmap(0)
                case .timestamp: values[column.name] = .timestamp(now)
                case .float: values[column.name] = .float(0)
                default: throw StorageError.invalidQuery(detail: "unexpected required historical fact field")
                }
            }
        }
        for (key, value) in ["id": "legacy", "subject": "kept", "predicate": "is", "object": "unchanged"] {
            values[key] = .text(value)
        }
        _ = try await storage.rowStore.insert(table: "kg_facts", values: values)
        return storage
    }

    private func legacy(_ storage: any Storage) async throws -> StorageRow {
        try #require(try await storage.rowStore.query(table: "kg_facts",
            where: .eq(Column(table: "kg_facts", name: "id"), .text("legacy")),
            orderBy: [], limit: 1, offset: nil).first)
    }

    @Test("the frozen 1.14 composite is the frozen 1.15 one without the mask, one version lower")
    func frozenComposite() {
        let frozen = GeniusLocusKitSchema.preTemplateMaskEstateSchemaDeclaration
        #expect(frozen.version == GeniusLocusKitSchema.preQualityRankEstateSchemaDeclaration.version - 1)
        #expect(!frozen.tables.first { $0.name == "kg_facts" }!.columns.contains { $0.name == "template_bitmap" })
        #expect(GeniusLocusKitSchema.replicationDeclaration.tables.first { $0.name == "kg_facts" }!
            .columns.contains { $0.name == "template_bitmap" })
    }

    @Test("a format 1.14 estate gains the mask at 0 and stamps 1.15 once")
    func upgradesOnce() async throws {
        let directory = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString)
        try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: directory) }
        let url = directory.appendingPathComponent("estate.sqlite")
        let old = try await historical(url, stamp: .v1_14)
        let before = try await legacy(old)
        #expect(before["template_bitmap"] == nil)
        try await TemplateMaskMigration.run(storage: old, admission: mintSchemaUpgradeAdmission(), now: now)
        await old.close()
        // Read the upgraded file through a fresh storage, as the next open does.
        let storage = try SQLiteStorage(configuration: EstateConfiguration(estateID: UUID(),
            backend: .sqlite(url: url, busyTimeout: 5)))
        // The capsule's target is the frozen 1.15 layout; 1.15 → 1.16 follows.
        try await storage.openExisting(schema: GeniusLocusKitSchema.preQualityRankEstateSchemaDeclaration)
        let after = try await legacy(storage)
        #expect(after["template_bitmap"] == .bitmap(0) || after["template_bitmap"] == .int(0))
        for (key, value) in before.values { #expect(after[key] == value, "\(key)") }
        #expect(try await storage.currentSchemaVersion(for: LocusKitSchema.kitID) == 22)
        #expect(try await storage.currentSchemaVersion(for: GeniusLocusKitSchema.kitID)
            == GeniusLocusKitSchema.preQualityRankEstateSchemaDeclaration.version)
        #expect(try await EstateFormatStore(storage: storage).readIfPresent() == .v1_15)
        try await TemplateMaskMigration.run(storage: storage, admission: mintSchemaUpgradeAdmission(), now: now.addingTimeInterval(1))
        #expect(try await storage.rowStore.count(table: "kg_facts", where: nil) == 1)
        #expect(try await EstateFormatStore(storage: storage).readIfPresent() == .v1_15)
        await storage.close()
    }

    @Test("a LocusKit layout below v21 is refused without a climb or a stamp", arguments: [
        (stored: 10, refused: true, reached: 10, stamp: EstateFormatVersion.v1_14),
        (stored: 20, refused: true, reached: 20, stamp: EstateFormatVersion.v1_14),
        (stored: 21, refused: false, reached: 22, stamp: EstateFormatVersion.v1_15),
    ])
    func locusLayoutFloor(_ row: (stored: Int, refused: Bool, reached: Int, stamp: EstateFormatVersion)) async throws {
        let directory = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString)
        try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: directory) }
        let storage = try await historical(directory.appendingPathComponent("estate.sqlite"),
                                           stamp: .v1_14, locusVersion: row.stored)
        var refused = false
        do {
            try await TemplateMaskMigration.run(storage: storage, admission: mintSchemaUpgradeAdmission(), now: now)
        } catch let TemplateMaskMigration.Error.unsupportedFormat(found) {
            #expect(found == .v1_14)
            refused = true
        }
        #expect(refused == row.refused)
        #expect(try await storage.currentSchemaVersion(for: LocusKitSchema.kitID) == row.reached)
        #expect(try await EstateFormatStore(storage: storage).readIfPresent() == row.stamp)
        await storage.close()
    }

    @Test("any other stamp is refused without change")
    func refusesOtherStamps() async throws {
        let directory = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString)
        try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: directory) }
        let storage = try await historical(directory.appendingPathComponent("estate.sqlite"), stamp: .v1_13)
        await #expect(throws: TemplateMaskMigration.Error.self) { try await TemplateMaskMigration.run(storage: storage, admission: mintSchemaUpgradeAdmission(), now: now) }
        #expect(try await legacy(storage)["template_bitmap"] == nil)
        #expect(try await storage.currentSchemaVersion(for: LocusKitSchema.kitID) == 21)
        #expect(try await EstateFormatStore(storage: storage).readIfPresent() == .v1_13)
        await storage.close()
    }
}
