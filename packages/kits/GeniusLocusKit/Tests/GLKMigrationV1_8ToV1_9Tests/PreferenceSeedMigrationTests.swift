// Tests for the GLK 1.8 → 1.9 preference-seed migration capsule: G1, G2, G2b, G2c,
// G3, the chain from v1_8 and the chest switches (the cross-reference below says
// where each is). G1: a 1.8 estate gains the five seeded preference keys
// and is stamped v1_9. G2: an existing "off" value survives
// the capsule, whether the preferences table holds it or an older build left it in
// the manifest for the upgrade's fold.
//
// Enabled by the MigrationV1_8ToV1_9 trait (GLK_MIGRATION_V1_8_TO_V1_9 define).

#if GLK_MIGRATION_V1_8_TO_V1_9

import Foundation
import LocusKit
import PersistenceKit
import PersistenceKitSchemaMigrations
import PersistenceKitInMemory
import PersistenceKitSQLite
import Testing
@testable import GeniusLocusKitSchemaMigrations
@testable import GeniusLocusKit

// G1 is here; G2, G2b and G2c are in PreferenceSeedMigrationTests+PreservedValues.swift, G3, the chain
// and the chest switches in PreferenceSeedMigrationTests+ExtractorChainAndChest.swift, and the estate maker
// in PreferenceSeedMigrationTestsSupport.swift.

// MARK: - G1 a 1.8 estate gains five keys and the v1_9 stamp

@Test("G1: migration seeds the five preference keys and stamps v1_9")
func migrationSeedsFivePreferencesAndStampsV1_9() async throws {
    let (kit, handle, storage) = try await makeEstate()

    // Every seeded key must be absent before the capsule runs.
    for key in GeniusLocusKit.preferenceSeedKeys {
        let rawBefore = try? await kit.preferenceTable(for: handle).setting(key.rawValue)
        #expect(rawBefore == nil, "\(key.rawValue) must be absent before migration")
    }
    #expect(GeniusLocusKit.preferenceSeedKeys.count == 5)
    #expect(!GeniusLocusKit.preferenceSeedKeys.contains(.factExtraction))
    #expect(!GeniusLocusKit.preferenceSeedKeys.contains(.factExtractor),
            "fact_extractor is not seeded; absent reads as .nuextract by default")

    try await kit.runPreferenceSeedMigration(handle: handle, admission: mintSchemaUpgradeAdmission(), now: testNow)

    // Each key is now physically present as "on".
    for key in GeniusLocusKit.preferenceSeedKeys {
        let rawAfter = try? await kit.preferenceTable(for: handle).setting(key.rawValue)
        #expect(rawAfter == "on", "migration must seed \(key.rawValue) = on")
        #expect(try await kit.provisionedPreference(key, for: handle) == .on)
    }
    // The table exists and is empty.
    #expect(try await storage.currentSchemaVersion(for: "GLKRecallRatings") == 1,
            "recall_ratings ladder must record version 1")
    #expect(try await storage.rowStore.count(table: "recall_ratings", where: nil) == 0)
    // The capsule stamps v1_9; later capsules carry the estate to current.
    let stamp = try await EstateFormatStore(storage: storage).readIfPresent()
    #expect(stamp == .v1_9, "capsule must stamp v1_9")
    #expect(EstateFormatVersion.current == EstateFormatVersion(major: 1, minor: 19),
            "current format is the 1.19 posture declaration stamp layout")
}

#endif
