#if GLK_MIGRATION_V1_8_TO_V1_9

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

// GLK 1.8 → 1.9 capsule: the fact_extractor preference (G3), the chain from v1_8, and the chest switches
// that are never seeded (outside the trait guard, as they were).

// MARK: - G3 fact_extractor absent reads as .nuextract and accepts .apple

@Test("G3: absent fact_extractor reads .nuextract; provisionPreference(.factExtractor, .apple) reads back .apple; on is refused")
func factExtractorPreferenceBehaviour() async throws {
    let (kit, handle, _) = try await makeEstate()

    // Absent → default .nuextract.
    let absent = try await kit.provisionedPreference(.factExtractor, for: handle)
    #expect(absent == .nuextract)

    // Write .apple and read it back.
    try await kit.provisionPreference(.factExtractor, .apple, for: handle, now: Date(timeIntervalSince1970: 1_700_000_000))
    let stored = try await kit.provisionedPreference(.factExtractor, for: handle)
    #expect(stored == .apple)

    // .on is outside the allowed values for fact_extractor and must be refused.
    do {
        try await kit.provisionPreference(.factExtractor, .on, for: handle, now: Date(timeIntervalSince1970: 1_700_000_000))
        Issue.record("expected throw for disallowed value .on on fact_extractor")
    } catch is GeniusLocusKitError {
        // Expected path: invalidManifest error.
    }
}

// MARK: - Chain from v1_8 reaches current through the 1.8→1.9 capsule

@Test("Chain from v1_8: reaches v1_9 with the preferences seeded")
func chainFromV1_8EstateReachesCurrentFormat() async throws {
    let (kit, handle, storage) = try await makeEstate(stampedAt: .v1_8)
    await #expect(throws: GLKMigrationCatalogError.migrationRequired(
        cause: .formatStamp(stored: .v1_8, required: .current))) {
        try await GLKMigrationCatalog.prepare(kit: kit, handle: handle, now: testNow)
    }
    #expect(try await EstateFormatStore(storage: storage).readIfPresent() == .v1_8)
    let prep = try await GLKMigrationCatalog.upgrade(kit: kit, handle: handle, admission: mintSchemaUpgradeAdmission(), queue: makeInMemoryQueue(), now: testNow)
    #expect(prep.format == .current)
    #expect(try await EstateFormatStore(storage: storage).readIfPresent() == .current)
    let rawAfter = try? await kit.preferenceTable(for: handle).setting(EstatePreferenceKey.consolidation.rawValue)
    #expect(rawAfter == "on", "the chain must run the 1.8→1.9 capsule, which seeds the keys")
}

#endif

// MARK: - ADR-027: the chest switches are never seeded and read .off when absent

@Test("chest_contradiction_candidates and chest_recall_diversity are unseeded and default off")
func chestSwitchesAreUnseededAndDefaultOff() async throws {
    let (kit, handle, _) = try await makeEstate()
    let chestKeys: [EstatePreferenceKey] = [.chestContradictionCandidates, .chestRecallDiversity]
    for key in chestKeys {
        #expect(key.defaultValue == .off)
        #expect(key.allowedValues == [.on, .off])
        #expect(!GeniusLocusKit.preferenceSeedKeys.contains(key), "\(key.rawValue) is never seeded")
    }
    try await kit.runPreferenceSeedMigration(handle: handle, admission: mintSchemaUpgradeAdmission(), now: testNow)
    for key in chestKeys {
        let raw = try? await kit.preferenceTable(for: handle).setting(key.rawValue)
        #expect(raw == nil, "the migration leaves \(key.rawValue) absent")
        #expect(try await kit.provisionedPreference(key, for: handle) == .off)
    }
    // Setting one on is an ordinary preference write; the other stays off.
    try await kit.provisionPreference(.chestRecallDiversity, .on, for: handle, now: Date(timeIntervalSince1970: 1_700_000_000))
    #expect(try await kit.provisionedPreference(.chestRecallDiversity, for: handle) == .on)
    #expect(try await kit.provisionedPreference(.chestContradictionCandidates, for: handle) == .off)
}
