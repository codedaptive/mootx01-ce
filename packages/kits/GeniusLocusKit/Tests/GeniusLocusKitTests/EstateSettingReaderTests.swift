// EstateSettingReaderTests.swift
// EstateSettingReaderTests: every moved preference reads and writes through the estate preferences table.

import Foundation
import Testing
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import SQLite3
@testable import GeniusLocusKit
import GeniusLocusKitTestSupport

@Suite("Estate settings — every moved preference reads and writes through the table", .scratchDirectory)
struct EstateSettingReaderTests {
    private func openEstate() async throws -> (GeniusLocusKit, EstateHandle, LocusKit.Estate, any Storage) {
        let kit = GeniusLocusKit()
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let owner = OwnerCredentials(ownerIdentifier: "settings")
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: fixedReferenceTime)
        let handle = try await kit.open(storage: storage, owner: owner, identityKeyStore: InMemoryEstateIdentityKeyStore(), now: fixedReferenceTime)
        return (kit, handle, try await kit.estate(for: handle), storage)
    }

    @Test("the writers land table rows, the manifest holds none, and the readers read them")
    func writersAndReaders() async throws {
        let (kit, handle, estate, storage) = try await openEstate()
        try await kit.provisionPreference(.consolidation, .off, for: handle, now: fixedNow)
        try await kit.provisionPreference(.chestRecallDiversity, .on, for: handle, now: fixedNow)
        try await kit.provisionFactConfidenceFloor(0.25, for: handle, now: fixedNow)
        try await kit.provisionModesConfig(ModesManifest(stickyEnabled: false, coachingCalls: 7), for: handle, now: fixedNow)
        try await kit.setFeaturePreference(FeaturePreference(taskID: "lattice-score", enabled: false), for: handle, now: fixedNow)
        let table = try await kit.preferenceTable(for: handle)
        #expect(try await table.setting("consolidation") == "off")
        #expect(try await table.setting("chest_recall_diversity") == "on")
        #expect(try await table.setting("fact_confidence_floor") == "0.25")
        #expect(try await table.setting("modes_config") == #"{"coaching_calls":7,"sticky_enabled":false}"#)
        #expect(try await table.settings(prefix: "feature_preference.").keys.sorted() == ["feature_preference.lattice-score"])
        #expect(try await stamp("consolidation", in: storage) == "2026-09-21T14:13:20Z")
        for key in ["consolidation", "chest_recall_diversity", "fact_confidence_floor", "modes_config", "feature_preference.lattice-score"] {
            #expect(try await estate.meta(key: key) == nil, "the manifest holds no \(key)")
        }
        #expect(try await kit.provisionedPreference(.consolidation, for: handle) == .off)
        #expect(try await kit.provisionedFactConfidenceFloor(for: handle) == 0.25)
        #expect(try await kit.provisionedModesConfig(for: handle) == ModesManifest(stickyEnabled: false, coachingCalls: 7))
        #expect(try await kit.featurePreference(taskID: "lattice-score", for: handle).enabled == false)
        #expect(try await kit.workerPreferences(for: handle)["feature_preference.lattice-score"]?.contains(#""enabled":false"#) == true)
    }

    @Test("a manifest row alone is not read: the readers read the table only")
    func noManifestFallback() async throws {
        let (kit, handle, estate, _) = try await openEstate()
        try await estate.setMeta(key: "consolidation", value: "off")
        try await estate.setMeta(key: "cross_encoder_routing", value: "off")
        try await estate.setMeta(key: "fact_confidence_floor", value: "0.9")
        try await estate.setMeta(key: "modes_config", value: #"{"coaching_calls":3,"sticky_enabled":false}"#)
        try await estate.setMeta(key: "feature_preference.lattice-score", value: #"{"enabled":false,"taskID":"lattice-score"}"#)
        #expect(try await kit.provisionedPreference(.consolidation, for: handle) == .on)
        #expect(await kit.provisionedRecallRoutePreferences(for: handle)[EstatePreferenceKey.crossEncoderRouting.rawValue] == true)
        #expect(try await kit.storedFactConfidenceFloor(for: handle) == nil)
        #expect(try await kit.provisionedModesConfig(for: handle) == .default)
        #expect(try await kit.featurePreference(taskID: "lattice-score", for: handle).enabled == true)
        #expect(try await kit.workerPreferenceJSON(key: "feature_preference.lattice-score", for: handle) == nil)
    }
}
