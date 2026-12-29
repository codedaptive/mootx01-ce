import Testing
import Foundation
import GeniusLocusKit
@testable import VaultKit
import VaultKitTestSupport

// VaultResidentStartRefusalTests.swift
//
// VaultResidentService.start refuses a poll interval below 1 second (S-651, S-654).
// Integration (rule 11): each service runs over a real GeniusLocusKit estate, on the
// in-memory vault. Each test fixes the service clock at an instant after the estate opens.

@Suite("VaultResidentStartRefusal")
struct VaultResidentStartRefusalTests {

    @Test("Service start refuses a zero vault poll interval and stays stopped")
    func startRefusesZeroVaultPollInterval() async throws {
        let (kit, handle) = try await openResidentTestEstate(ownerPrefix: "resident-tests")
        let now = Date(timeIntervalSince1970: 1_790_000_000)
        let service = VaultResidentService(
            kit: kit, handle: handle, files: MemoryResidentVaultFiles(), pollIntervalSeconds: 0, now: { now })

        let error = await #expect(throws: VaultResidentError.invalidPollInterval(
            setting: "vault poll interval", seconds: 0)) {
            try await service.start()
        }
        #expect(error?.description == "VaultResidentService: the vault poll interval must be at least 1 second (got 0)")
        // A started service would answer a second start() as a no-op; a stopped one refuses again.
        await #expect(throws: VaultResidentError.invalidPollInterval(setting: "vault poll interval", seconds: 0)) {
            try await service.start()
        }
    }

    @Test("Service start refuses a zero estate poll interval")
    func startRefusesZeroEstatePollInterval() async throws {
        let (kit, handle) = try await openResidentTestEstate(ownerPrefix: "resident-tests")
        let now = Date(timeIntervalSince1970: 1_790_000_000)
        let service = VaultResidentService(
            kit: kit, handle: handle, files: MemoryResidentVaultFiles(), estatePollSeconds: 0, now: { now })

        await #expect(throws: VaultResidentError.invalidPollInterval(setting: "estate poll interval", seconds: 0)) {
            try await service.start()
        }
    }

    @Test("Service start checks the vault interval, then the estate interval, before the vault directory")
    func startChecksVaultIntervalFirst() async throws {
        let (kit, handle) = try await openResidentTestEstate(ownerPrefix: "resident-tests")
        let now = Date(timeIntervalSince1970: 1_790_000_000)
        let service = VaultResidentService(
            kit: kit, handle: handle, files: MemoryResidentVaultFiles(rootExists: false),
            pollIntervalSeconds: 0, estatePollSeconds: 0, now: { now })

        await #expect(throws: VaultResidentError.invalidPollInterval(setting: "vault poll interval", seconds: 0)) {
            try await service.start()
        }
    }

    @Test("Service start refuses a negative vault poll interval without trapping")
    func startRefusesNegativeVaultPollInterval() async throws {
        let (kit, handle) = try await openResidentTestEstate(ownerPrefix: "resident-tests")
        let now = Date(timeIntervalSince1970: 1_790_000_000)
        let service = VaultResidentService(
            kit: kit, handle: handle, files: MemoryResidentVaultFiles(), pollIntervalSeconds: -5, now: { now })

        await #expect(throws: VaultResidentError.invalidPollInterval(setting: "vault poll interval", seconds: -5)) {
            try await service.start()
        }
    }
}
