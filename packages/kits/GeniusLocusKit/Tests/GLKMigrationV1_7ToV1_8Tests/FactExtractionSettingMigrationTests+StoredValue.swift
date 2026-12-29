#if GLK_MIGRATION_V1_7_TO_V1_8

import Foundation
import PersistenceKitSchemaMigrations
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import Testing
@testable import GeniusLocusKitSchemaMigrations
@testable import GeniusLocusKit

// GLK 1.7 → 1.8 capsule: a stored fact_extraction value, a manifest-held value and an unreadable table
// row are kept, never seeded over (G3, G3b, G3c).

// MARK: - G3 stored value preserved

@Test("G3: migration preserves a stored setting", arguments: [EstatePreferenceValue.off, .on])
func migrationPreservesStoredValue(value: EstatePreferenceValue) async throws {
    let (kit, handle, storage) = try await makeEstate()

    try await kit.provisionPreference(.factExtraction, value, for: handle, now: Date(timeIntervalSince1970: 1_700_000_000))

    // Run the capsule.
    try await kit.runFactExtractionSettingMigration(handle: handle, now: testNow)

    // The capsule must not overwrite an existing value; the stamp advances to v1_8.
    let after = try await kit.provisionedPreference(.factExtraction, for: handle)
    #expect(after == value, "capsule must not overwrite an existing value")
    let raw = try? await kit.preferenceTable(for: handle).setting(EstatePreferenceKey.factExtraction.rawValue)
    #expect(raw == value.rawValue)
    let stamp = try await EstateFormatStore(storage: storage).readIfPresent()
    #expect(stamp == .v1_8, "capsule stamps v1_8 even when the value is pre-set")
}

@Test("G3b: a fact_extraction an older build left in the manifest is not seeded over, so the fold carries it")
func migrationLeavesManifestHeldValueForTheFold() async throws {
    let (kit, handle, storage) = try await makeEstate()
    try await kit.estate(for: handle).setMeta(key: EstatePreferenceKey.factExtraction.rawValue, value: "off")

    try await kit.runFactExtractionSettingMigration(handle: handle, now: testNow)

    #expect(try await kit.preferenceTable(for: handle).setting(EstatePreferenceKey.factExtraction.rawValue) == nil,
            "no seed over a manifest-held value")
    try await EstateFormatStore(storage: storage).stamp(.current, now: testNow)
    let folded = try await ManifestPreferenceFold.run(
        storage: storage, admission: mintSchemaUpgradeAdmission(), table: kit.preferenceTable(for: handle), now: testNow)
    #expect(folded.copied == [EstatePreferenceKey.factExtraction.rawValue])
    #expect(try await kit.provisionedPreference(.factExtraction, for: handle) == .off)
}

@Test("G3c: a fact_extraction table row whose value does not read as text is held, not seeded over")
func migrationHoldsUnreadableTableRow() async throws {
    let (kit, handle, storage) = try await makeEstate()
    let table = try await kit.preferenceTable(for: handle)
    try await table.ensure()
    _ = try await storage.rowStore.upsert(table: EstatePreferenceTable.tableName, values: [
        "key": .text(EstatePreferenceKey.factExtraction.rawValue), "value": .blob(Data([0x01, 0x02])),
        "updated_at": .text("2026-01-01T00:00:00Z")], conflictColumns: ["key"])

    try await kit.runFactExtractionSettingMigration(handle: handle, now: testNow)

    let rows = try await storage.rowStore.query(table: EstatePreferenceTable.tableName,
        where: .eq(Column(table: EstatePreferenceTable.tableName, name: "key"), .text(EstatePreferenceKey.factExtraction.rawValue)))
    #expect(rows.first?.values["value"] == .blob(Data([0x01, 0x02])), "the capsule does not seed over it")
}

#endif
