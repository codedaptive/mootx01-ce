// Tests for the GLK 1.7 → 1.8 migration capsule and the EstatePreference
// accessor pair on the fact_extraction key. Nine tests: the six capsule gates G1–G6 (enum default,
// absent-means-off seeding, stored-value preservation, stamp advance,
// idempotent re-run, unrecognised-value fallback), where G3 is three tests (G3, which
// is parameterised over off and on, G3b and G3c), and one chain test (an
// estate stamped v1_7 driven through GLKMigrationCatalog.prepare reaches
// .current with the key seeded).
//
// The catalog's 1.6→1.7 vacuum guard (`found < .v1_7`) is gated where the
// vacuum fixture lives: WholeRecordFloatVacuumMigrationTests §8 seeds the
// rows the vacuum would delete and asserts they survive a chain from v1_7.
// This target carries no SynapseKit or CorpusKit product and cannot seed
// those rows.
//
// Enabled by the MigrationV1_7ToV1_8 trait (GLK_MIGRATION_V1_7_TO_V1_8 define).

#if GLK_MIGRATION_V1_7_TO_V1_8

import Foundation
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import Testing
@testable import GeniusLocusKitSchemaMigrations
@testable import GeniusLocusKit

// G1 and G2 are here; G3, G3b and G3c are in FactExtractionSettingMigrationTests+StoredValue.swift, G4-G6
// and the chain test in FactExtractionSettingMigrationTests+StampAndRerun.swift, and the estate maker in
// FactExtractionSettingMigrationTestsSupport.swift.

// MARK: - G1 EstatePreferenceKey defaultValue

@Test("G1: EstatePreferenceKey.defaultValue returns the correct per-key default")
func estatePreferenceKeyDefaultValue() {
    #expect(EstatePreferenceKey.factExtraction.defaultValue == .off)
    #expect(EstatePreferenceKey.factExtraction.defaultValue.rawValue == "off")
    #expect(EstatePreferenceKey.factExtractor.defaultValue == .nuextract)
    #expect(EstatePreferenceKey.factExtraction.rawValue == "fact_extraction")
    #expect(EstatePreferenceKey.factExtractor.rawValue == "fact_extractor")
    // Roundtrip the rawValue initializer for on/off.
    #expect(EstatePreferenceValue(rawValue: "on") == .on)
    #expect(EstatePreferenceValue(rawValue: "off") == .off)
    // Roundtrip for the extractor values.
    #expect(EstatePreferenceValue(rawValue: "nuextract") == .nuextract)
    #expect(EstatePreferenceValue(rawValue: "apple") == .apple)
    #expect(EstatePreferenceValue(rawValue: "garbage") == nil)
}

// MARK: - G2 absent-means-off seeding

@Test("G2: migration seeds fact_extraction=off when the key is absent")
func migrationSeedsFactExtractionWhenAbsent() async throws {
    let (kit, handle, storage) = try await makeEstate()

    // The key must be absent before migration runs.
    let rawBefore = try? await kit.preferenceTable(for: handle).setting(EstatePreferenceKey.factExtraction.rawValue)
    #expect(rawBefore == nil, "key must be absent before migration")

    let settingBefore = try await kit.provisionedPreference(.factExtraction, for: handle)
    #expect(settingBefore == .off)

    // Run the capsule.
    try await kit.runFactExtractionSettingMigration(handle: handle, now: testNow)

    // The capsule persists the disabled default.
    let rawAfter = try? await kit.preferenceTable(for: handle).setting(EstatePreferenceKey.factExtraction.rawValue)
    #expect(rawAfter == "off", "migration must seed fact_extraction = off")
    let settingAfter = try await kit.provisionedPreference(.factExtraction, for: handle)
    #expect(settingAfter == .off)
}

#endif
