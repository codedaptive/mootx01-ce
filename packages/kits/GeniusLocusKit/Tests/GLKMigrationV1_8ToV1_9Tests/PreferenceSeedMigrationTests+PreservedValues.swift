#if GLK_MIGRATION_V1_8_TO_V1_9

import Foundation
import PersistenceKitSchemaMigrations
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import Testing
@testable import GeniusLocusKitSchemaMigrations
@testable import GeniusLocusKit

// GLK 1.8 → 1.9 capsule: a manifest-held value, an unreadable table row and an explicit off are kept,
// never seeded over (G2b, G2c, G2).

// MARK: - G2b a manifest value an older build left is not seeded over

@Test("G2b: a value an older build left in the manifest is not seeded over, so the fold can carry it")
func migrationLeavesManifestHeldValueForTheFold() async throws {
    let (kit, handle, storage) = try await makeEstate()
    try await kit.estate(for: handle).setMeta(key: EstatePreferenceKey.consolidation.rawValue, value: "off")

    try await kit.runPreferenceSeedMigration(handle: handle, admission: mintSchemaUpgradeAdmission(), now: testNow)

    #expect(try await kit.preferenceTable(for: handle).setting(EstatePreferenceKey.consolidation.rawValue) == nil,
            "no seed over a manifest-held value")
    try await EstateFormatStore(storage: storage).stamp(.current, now: testNow)
    let folded = try await ManifestPreferenceFold.run(
        storage: storage, admission: mintSchemaUpgradeAdmission(), table: kit.preferenceTable(for: handle), now: testNow)
    #expect(folded.copied == [EstatePreferenceKey.consolidation.rawValue])
    #expect(try await kit.provisionedPreference(.consolidation, for: handle) == .off)
}

// MARK: - G2c a table row whose value does not read is held

@Test("G2c: a table row whose value does not read as text is held, not seeded over")
func migrationHoldsUnreadableTableRow() async throws {
    let (kit, handle, storage) = try await makeEstate()
    let table = try await kit.preferenceTable(for: handle)
    try await table.ensure()
    _ = try await storage.rowStore.upsert(table: EstatePreferenceTable.tableName, values: [
        "key": .text(EstatePreferenceKey.consolidation.rawValue), "value": .blob(Data([0x01, 0x02])),
        "updated_at": .text("2026-01-01T00:00:00Z")], conflictColumns: ["key"])

    try await kit.runPreferenceSeedMigration(handle: handle, admission: mintSchemaUpgradeAdmission(), now: testNow)

    let rows = try await storage.rowStore.query(table: EstatePreferenceTable.tableName,
        where: .eq(Column(table: EstatePreferenceTable.tableName, name: "key"), .text(EstatePreferenceKey.consolidation.rawValue)))
    #expect(rows.first?.values["value"] == .blob(Data([0x01, 0x02])), "the capsule does not seed over it")
}

// MARK: - G2 an existing "off" survives

@Test("G2: migration preserves an explicit .off value and still stamps v1_9")
func migrationPreservesExplicitOff() async throws {
    let (kit, handle, storage) = try await makeEstate()

    // Pre-write .off for one seeded key through the provisioner.
    try await kit.provisionPreference(.maintenance, .off, for: handle, now: Date(timeIntervalSince1970: 1_700_000_000))

    try await kit.runPreferenceSeedMigration(handle: handle, admission: mintSchemaUpgradeAdmission(), now: testNow)

    // The pre-set key keeps "off"; the other four are seeded "on".
    #expect(try await kit.provisionedPreference(.maintenance, for: handle) == .off,
            "capsule must not overwrite an existing value")
    let raw = try? await kit.preferenceTable(for: handle).setting(EstatePreferenceKey.maintenance.rawValue)
    #expect(raw == "off")
    for key in GeniusLocusKit.preferenceSeedKeys where key != .maintenance {
        #expect(try await kit.provisionedPreference(key, for: handle) == .on)
    }
    let stamp = try await EstateFormatStore(storage: storage).readIfPresent()
    #expect(stamp == .v1_9, "capsule stamps v1_9 even when a value is pre-set")
}

#endif
