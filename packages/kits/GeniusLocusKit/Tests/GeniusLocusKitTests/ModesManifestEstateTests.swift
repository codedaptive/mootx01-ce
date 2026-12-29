// ModesManifestEstateTests.swift
//
// ModesManifest provisionModesConfig / provisionedModesConfig round-trip on a live
// in-memory estate: cases (c) and (h) listed in ModesManifestTests.swift.

import Testing
import Foundation
import PersistenceKit
import PersistenceKitInMemory
import LocusKit
@testable import GeniusLocusKit

// MARK: - Estate verb round-trip tests (in-memory estate)

@Suite("ModesManifest — estate verb round-trip", .serialized)
struct ModesManifestEstateTests {

    private func openEmptyEstate(owner ownerID: String = "modes-manifest-test") async throws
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

    @Test("absent modes_config key returns spec-default config (stickyEnabled=true, coachingCalls=25)")
    func absentKeyReturnsDefault() async throws {
        let (kit, handle) = try await openEmptyEstate(owner: "modes-absent-key-test")
        let config = try await kit.provisionedModesConfig(for: handle)
        #expect(config == ModesManifest.default)
        #expect(config.stickyEnabled == true)
        #expect(config.coachingCalls == 25)
    }

    // MARK: (h) Provision + read-back

    @Test("provisioned ModesManifest(stickyEnabled:false, coachingCalls:10) reads back unchanged")
    func provisionedModesConfigReadsBack() async throws {
        let (kit, handle) = try await openEmptyEstate(owner: "modes-provision-readback-test")
        let written = ModesManifest(stickyEnabled: false, coachingCalls: 10)
        try await kit.provisionModesConfig(written, for: handle, now: Date(timeIntervalSince1970: 1_700_000_000))
        let read = try await kit.provisionedModesConfig(for: handle)
        #expect(read == written)
        #expect(read.stickyEnabled == false)
        #expect(read.coachingCalls == 10)
    }

    @Test("provisioned modes config overwrite is reflected on next read")
    func provisionedModesConfigOverwrite() async throws {
        let (kit, handle) = try await openEmptyEstate(owner: "modes-overwrite-test")
        let first = ModesManifest(stickyEnabled: false, coachingCalls: 0)
        try await kit.provisionModesConfig(first, for: handle, now: Date(timeIntervalSince1970: 1_700_000_000))
        let second = ModesManifest(stickyEnabled: true, coachingCalls: 50)
        try await kit.provisionModesConfig(second, for: handle, now: Date(timeIntervalSince1970: 1_700_000_000))
        let read = try await kit.provisionedModesConfig(for: handle)
        #expect(read == second)
        #expect(read != first)
    }

    @Test("provisioning .default reads back as .default")
    func provisioningDefaultReadsBack() async throws {
        let (kit, handle) = try await openEmptyEstate(owner: "modes-default-provision-test")
        try await kit.provisionModesConfig(.default, for: handle, now: Date(timeIntervalSince1970: 1_700_000_000))
        let read = try await kit.provisionedModesConfig(for: handle)
        #expect(read == ModesManifest.default)
    }

    @Test("golden pin: stickyEnabled=false, coachingCalls=2 round-trips exactly")
    func goldenPin() async throws {
        // Discriminating pin: both fields non-default. Fails if either field
        // is ignored, coerced, or silently replaced with the spec constant.
        let (kit, handle) = try await openEmptyEstate(owner: "modes-golden-pin-test")
        let pin = ModesManifest(stickyEnabled: false, coachingCalls: 2)
        try await kit.provisionModesConfig(pin, for: handle, now: Date(timeIntervalSince1970: 1_700_000_000))
        let read = try await kit.provisionedModesConfig(for: handle)
        #expect(read.stickyEnabled == false)
        #expect(read.coachingCalls == 2)
        #expect(read == pin)
        #expect(read != ModesManifest.default)
    }
}
