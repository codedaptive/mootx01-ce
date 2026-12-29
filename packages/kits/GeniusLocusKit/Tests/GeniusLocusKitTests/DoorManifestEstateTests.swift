// DoorManifestEstateTests.swift
// DoorManifest estate verb round-trip on a live in-memory estate.

import Testing
import Foundation
import PersistenceKit
import PersistenceKitInMemory
import LocusKit
@testable import GeniusLocusKit

// MARK: - Estate verb round-trip tests (in-memory estate)

@Suite("DoorManifest — estate verb round-trip", .serialized)
struct DoorManifestEstateTests {

    private func openEmptyEstate(owner ownerID: String = "door-manifest-test") async throws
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

    @Test("absent door_config key returns spec-default config (.matrixAware)")
    func absentKeyReturnsDefault() async throws {
        let (kit, handle) = try await openEmptyEstate(owner: "door-absent-key-test")
        let config = try await kit.provisionedDoorConfig(for: handle)
        #expect(config == DoorManifest.default)
        #expect(config.scoring == .matrixAware)
    }

    // MARK: (h) Provision + read-back

    @Test("provisioned DoorManifest(scoring:.rrf) reads back unchanged")
    func provisionedDoorConfigReadsBack() async throws {
        let (kit, handle) = try await openEmptyEstate(owner: "door-provision-readback-test")
        let written = DoorManifest(scoring: .rrf)
        try await kit.provisionDoorConfig(written, for: handle)
        let read = try await kit.provisionedDoorConfig(for: handle)
        #expect(read == written)
        #expect(read.scoring == .rrf)
    }

    @Test("provisioned door config overwrite is reflected on next read")
    func provisionedDoorConfigOverwrite() async throws {
        let (kit, handle) = try await openEmptyEstate(owner: "door-overwrite-test")
        let first = DoorManifest(scoring: .rrf)
        try await kit.provisionDoorConfig(first, for: handle)
        let second = DoorManifest(scoring: .matrixAware)
        try await kit.provisionDoorConfig(second, for: handle)
        let read = try await kit.provisionedDoorConfig(for: handle)
        #expect(read == second)
        #expect(read != first)
    }

    @Test("provisioning .default reads back as .default (.matrixAware)")
    func provisioningDefaultReadsBack() async throws {
        let (kit, handle) = try await openEmptyEstate(owner: "door-default-provision-test")
        try await kit.provisionDoorConfig(.default, for: handle)
        let read = try await kit.provisionedDoorConfig(for: handle)
        #expect(read == DoorManifest.default)
    }
}
