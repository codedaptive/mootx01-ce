// RecallTuningManifestEstateTests.swift
// RecallTuningManifestEstateTests: recall_tuning verb round-trip on an in-memory estate.

import Testing
import Foundation
import PersistenceKit
import PersistenceKitInMemory
import LocusKit
@testable import GeniusLocusKit

// MARK: - Estate verb round-trip tests (in-memory estate)

@Suite("RecallTuningManifest — estate verb round-trip", .serialized)
struct RecallTuningManifestEstateTests {

    private func openEmptyEstate(owner ownerID: String = "tuning-test") async throws
        -> (kit: GeniusLocusKit, handle: EstateHandle) {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: ownerID)
        let storage = InMemoryStorage(
            configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: fixedReferenceTime)
        let handle = try await kit.open(storage: storage, owner: owner, now: fixedReferenceTime)
        return (kit, handle)
    }

    // MARK: (c) Absent key returns .default

    @Test("absent recall_tuning key returns spec-default tuning")
    func absentKeyReturnsDefault() async throws {
        let (kit, handle) = try await openEmptyEstate(owner: "absent-key-test")
        let tuning = try await kit.provisionedRecallTuning(for: handle)
        #expect(tuning == RecallTuningManifest.default)
    }

    // MARK: (g) Provision + read-back

    @Test("provisioned tuning reads back unchanged")
    func provisionedTuningReadsBack() async throws {
        let (kit, handle) = try await openEmptyEstate(owner: "provision-readback-test")
        let written = RecallTuningManifest(rrfK: 80, mmrLambda: 0.6, rrfBm25Weight: 0.4, rrfVectorWeight: 0.6)
        try await kit.provisionRecallTuning(written, for: handle)
        let read = try await kit.provisionedRecallTuning(for: handle)
        #expect(read == written)
    }

    @Test("provisioned tuning overwrite is reflected on next read")
    func provisionedTuningOverwrite() async throws {
        let (kit, handle) = try await openEmptyEstate(owner: "overwrite-test")
        let first = RecallTuningManifest(rrfK: 80, mmrLambda: 0.6, rrfBm25Weight: 0.4, rrfVectorWeight: 0.6)
        try await kit.provisionRecallTuning(first, for: handle)
        let second = RecallTuningManifest(rrfK: 100, mmrLambda: 0.5, rrfBm25Weight: 0.5, rrfVectorWeight: 0.5)
        try await kit.provisionRecallTuning(second, for: handle)
        let read = try await kit.provisionedRecallTuning(for: handle)
        #expect(read == second)
        #expect(read != first)
    }

    @Test("provisioning default tuning reads back as default")
    func provisioningDefaultTuning() async throws {
        let (kit, handle) = try await openEmptyEstate(owner: "default-provision-test")
        try await kit.provisionRecallTuning(.default, for: handle)
        let read = try await kit.provisionedRecallTuning(for: handle)
        #expect(read == RecallTuningManifest.default)
    }
}
