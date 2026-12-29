#if GLK_MIGRATION_V1_7_TO_V1_8

import Foundation
import GeniusLocusKitTestSupport
import LocusKit
import PersistenceKit
import PersistenceKitSchemaMigrations
import PersistenceKitInMemory
import PersistenceKitSQLite
import Testing
@testable import GeniusLocusKitSchemaMigrations
@testable import GeniusLocusKit

// GLK 1.7 → 1.8 capsule: the v1_8 stamp, the idempotent re-run, the unrecognised-value fallback
// (G4-G6) and the chain from v1_7.

// MARK: - G4 stamp advance to v1_8

@Test("G4: migration stamps the estate format to v1_8")
func migrationStampsV1_8() async throws {
    let (kit, handle, storage) = try await makeEstate()

    try await kit.runFactExtractionSettingMigration(handle: handle, now: testNow)

    let stamp = try await EstateFormatStore(storage: storage).readIfPresent()
    #expect(stamp == .v1_8, "capsule must stamp v1_8")
}

// MARK: - G5 idempotent re-run

@Test("G5: running the capsule twice is idempotent")
func migrationIsIdempotent() async throws {
    let (kit, handle, storage) = try await makeEstate()

    // First run: seeds and stamps.
    try await kit.runFactExtractionSettingMigration(handle: handle, now: testNow)
    // Second run: must not throw.
    try await kit.runFactExtractionSettingMigration(handle: handle, now: testNow)

    let setting = try await kit.provisionedPreference(.factExtraction, for: handle)
    #expect(setting == .off, "second run must leave value at .off")
    let stamp = try await EstateFormatStore(storage: storage).readIfPresent()
    #expect(stamp == .v1_8, "second run must leave stamp at v1_8")
}

// MARK: - G6 accessor unrecognised-value fallback

@Test("G6: provisionedPreference(.factExtraction) returns .off when stored value is unrecognised (\"garbage\")")
func provisionedPreferenceReturnsOffForUnrecognisedValue_garbage() async throws {
    let (kit, handle, _) = try await makeEstate()

    // Write an unrecognised string directly into the setting row, bypassing
    // the typed provisioner, so the accessor's unrecognised-value branch runs.
    try await kit.preferenceTable(for: handle).setSetting(
        EstatePreferenceKey.factExtraction.rawValue, to: "garbage", now: Date(timeIntervalSince1970: 1_700_000_000))

    // The accessor uses the key's default for an unrecognised value.
    let result = try await kit.provisionedPreference(.factExtraction, for: handle)
    #expect(result == .off, "unrecognised value must fall back to .off")
}

// MARK: - Chain from v1_7 reaches current through the 1.7→1.8 capsule

// An estate stamped v1_7 driven through the chain entry point ends at .current
// with `fact_extraction` seeded: the seeded key is what shows the chain invoked
// this capsule rather than stamping on its own. Whether the chain skipped the
// 1.6→1.7 vacuum on the way is not observable on this bare fixture; that guard
// is gated by WholeRecordFloatVacuumMigrationTests §8.
@Test("Chain from v1_7: reaches current with fact_extraction seeded")
func chainFromV1_7EstateReachesCurrentFormat() async throws {
    let (kit, handle, storage) = try await makeEstate(stampedAt: .v1_7)
    let rawBefore = try? await kit.preferenceTable(for: handle).setting(EstatePreferenceKey.factExtraction.rawValue)
    #expect(rawBefore == nil, "key must be absent before the chain runs")
    let prep = try await GLKMigrationCatalog.upgrade(kit: kit, handle: handle, admission: mintSchemaUpgradeAdmission(), queue: makeInMemoryQueue(), now: testNow)
    #expect(prep.format == .current)
    #expect(try await EstateFormatStore(storage: storage).readIfPresent() == .current)
    let rawAfter = try? await kit.preferenceTable(for: handle).setting(EstatePreferenceKey.factExtraction.rawValue)
    #expect(rawAfter == "off", "the chain must run the 1.7→1.8 capsule, which seeds the key")
}

#endif
