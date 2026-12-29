// FactExtractionEnabledGuardTests.swift
//
// The fact-extraction `enabled` guard: `setFactExtractionEnabled` is the one
// writer of that flag. The generic preference writers refuse a change of it
// (an absent row counts as disabled) and pass a policy or profile edit that
// keeps it; the table's setting writers refuse the key outright.

import Foundation
import Testing
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import GeniusLocusKit

private let factKey = "feature_preference.fact-extraction"
private let refusal = DerivationStoreError.invalid(
    "feature_preference.fact-extraction is set only through setFactExtractionEnabled")
private let largeProfile = FeaturePreference(taskID: "fact-extraction", enabled: false,
    desiredQualityProfile: "large", upgradePolicy: .init(maximumSourcesPerBatch: 5))

/// The fact-extraction row an estate starts with.
enum FactRowSeed: String, Sendable, CustomTestStringConvertible {
    case absent, on, off, offLargeProfile
    var testDescription: String { rawValue }
}

private func openEstate(_ seed: FactRowSeed) async throws -> (GeniusLocusKit, EstateHandle) {
    let kit = GeniusLocusKit()
    let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
    let owner = OwnerCredentials(ownerIdentifier: "fact-guard")
    _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: fixedReferenceTime)
    let handle = try await kit.open(storage: storage, owner: owner, identityKeyStore: InMemoryEstateIdentityKeyStore(), now: fixedReferenceTime)
    switch seed {
    case .absent: break
    case .on: try await kit.setFactExtractionEnabled(true, for: handle, now: fixedNow)
    case .off: try await kit.setFactExtractionEnabled(false, for: handle, now: fixedNow)
    case .offLargeProfile: try await kit.setFeaturePreference(largeProfile, for: handle, now: fixedNow)
    }
    return (kit, handle)
}

private func storedRow(_ kit: GeniusLocusKit, _ handle: EstateHandle) async throws -> String? {
    try await kit.preferenceTable(for: handle).setting(factKey)
}

@Suite("Fact extraction enabled guard")
struct FactExtractionEnabledGuardTests {

    @Test("setFactExtractionEnabled opens and closes the gate and keeps policy and profile", arguments: [
        (FactRowSeed.absent, true, true, FeaturePreference(taskID: "fact-extraction", enabled: true)),
        (.absent, false, false, FeaturePreference(taskID: "fact-extraction", enabled: false)),
        (.on, false, false, FeaturePreference(taskID: "fact-extraction", enabled: false)),
        (.off, true, true, FeaturePreference(taskID: "fact-extraction", enabled: true)),
        (.offLargeProfile, true, true, FeaturePreference(taskID: "fact-extraction", enabled: true,
            desiredQualityProfile: "large", upgradePolicy: .init(maximumSourcesPerBatch: 5))),
    ])
    func setFactExtractionEnabled(seed: FactRowSeed, enabled: Bool, gateOpen: Bool, expected: FeaturePreference) async throws {
        let (kit, handle) = try await openEstate(seed)
        try await kit.setFactExtractionEnabled(enabled, for: handle, now: fixedNow)
        let gate = try await kit.localExecutionEligibility(for: handle, taskID: "fact-extraction", request: .backgroundBatch)
        if gateOpen {
            #expect(gate.eligibility != .disabled && gate.reason != "featureDisabled")
        } else {
            #expect(gate.eligibility == .disabled && gate.reason == "featureDisabled")
        }
        #expect(try await kit.featurePreference(taskID: "fact-extraction", for: handle) == expected)
        try await kit.close(handle)
    }

    @Test("setFactExtractionEnabled on a closed estate throws estateNotOpen")
    func setFactExtractionEnabledOnClosedEstate() async throws {
        let (kit, handle) = try await openEstate(.absent)
        try await kit.close(handle)
        await #expect(throws: GeniusLocusKitError.estateNotOpen(estateUUID: handle.estateUUID)) {
            try await kit.setFactExtractionEnabled(true, for: handle, now: fixedNow)
        }
        await #expect(throws: GeniusLocusKitError.estateNotOpen(estateUUID: handle.estateUUID)) {
            try await kit.setFeaturePreference(FeaturePreference(taskID: "fact-extraction", enabled: false),
                                               for: handle, now: fixedNow)
        }
    }

    /// `expected` nil: the write is refused and the row stays as it was.
    @Test("setFeaturePreference refuses a change of fact extraction's enabled, passes the rest", arguments: [
        (FactRowSeed.absent, FeaturePreference(taskID: "fact-extraction", enabled: true), nil),
        (.off, FeaturePreference(taskID: "fact-extraction", enabled: true), nil),
        (.on, FeaturePreference(taskID: "fact-extraction", enabled: false), nil),
        (.on, FeaturePreference(taskID: "fact-extraction", enabled: true, desiredQualityProfile: "large",
            upgradePolicy: .init(maximumSourcesPerBatch: 5)), FeaturePreference(taskID: "fact-extraction", enabled: true,
            desiredQualityProfile: "large", upgradePolicy: .init(maximumSourcesPerBatch: 5))),
        (.absent, FeaturePreference(taskID: "fact-extraction", enabled: false, desiredQualityProfile: "large"),
            FeaturePreference(taskID: "fact-extraction", enabled: false, desiredQualityProfile: "large")),
        (.absent, FeaturePreference(taskID: "lattice-score", enabled: false),
            FeaturePreference(taskID: "lattice-score", enabled: false)),
    ] as [(FactRowSeed, FeaturePreference, FeaturePreference?)])
    func setFeaturePreference(seed: FactRowSeed, preference: FeaturePreference, expected: FeaturePreference?) async throws {
        let (kit, handle) = try await openEstate(seed)
        let before = try await storedRow(kit, handle)
        if let expected {
            try await kit.setFeaturePreference(preference, for: handle, now: laterNow)
            #expect(try await kit.featurePreference(taskID: preference.taskID, for: handle) == expected)
        } else {
            await #expect(throws: refusal) { try await kit.setFeaturePreference(preference, for: handle, now: laterNow) }
            #expect(try await storedRow(kit, handle) == before)
        }
        try await kit.close(handle)
    }

    /// `expected` nil: the write is refused and the row stays as it was.
    @Test("setWorkerPreferenceJSON refuses a change of fact extraction's enabled, passes the rest", arguments: [
        (FactRowSeed.absent, #"{"taskId":"fact-extraction","enabled":true}"#, nil),
        (.off, #"{"taskId":"fact-extraction","enabled":true}"#, nil),
        (.on, #"{"taskId":"fact-extraction","enabled":false}"#, nil),
        (.on, #"{"taskId":"fact-extraction","enabled":true,"desiredQualityProfile":"large"}"#,
            FeaturePreference(taskID: "fact-extraction", enabled: true, desiredQualityProfile: "large")),
        (.absent, #"{"taskId":"fact-extraction","enabled":false}"#, FeaturePreference(taskID: "fact-extraction", enabled: false)),
    ] as [(FactRowSeed, String, FeaturePreference?)])
    func setWorkerPreferenceJSON(seed: FactRowSeed, json: String, expected: FeaturePreference?) async throws {
        let (kit, handle) = try await openEstate(seed)
        let before = try await storedRow(kit, handle)
        if let expected {
            try await kit.setWorkerPreferenceJSON(key: factKey, value: json, for: handle, now: laterNow)
            #expect(try await kit.featurePreference(taskID: "fact-extraction", for: handle) == expected)
        } else {
            await #expect(throws: refusal) {
                try await kit.setWorkerPreferenceJSON(key: factKey, value: json, for: handle, now: laterNow)
            }
            #expect(try await storedRow(kit, handle) == before)
        }
        try await kit.close(handle)
    }

    @Test("the table's setting writers refuse the fact-extraction key with nothing written", arguments: ["setSetting", "setSettings"])
    func tableSettingWriters(writer: String) async throws {
        let table = memoryTable()
        await #expect(throws: EstateSettingError.writtenOnlyBySetter(factKey)) {
            if writer == "setSetting" {
                try await table.setSetting(factKey, to: #"{"taskId":"fact-extraction","enabled":true}"#, now: fixedNow)
            } else {
                try await table.setSettings([("consolidation", "off"), (factKey, "{}")], now: fixedNow)
            }
        }
        #expect(try await table.exists() == false)
        #expect(EstateSettingError.writtenOnlyBySetter(factKey).description
            == "'feature_preference.fact-extraction' is set only through setFactExtractionEnabled")
    }
}
