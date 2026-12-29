import ContextDistillLib
import Foundation
import GeniusLocusKit
import LocusKit
import MootProductIdentity
import PersistenceKit
import PersistenceKitInMemory
import Testing
@testable import AriaMCP
import AriaMCPTestSupport

@Suite("Reference expansion limits", .scratchDirectory)
struct ReferenceExpansionLimitsTests {
    @Test func dispatcherReferenceExpansionLimitsComeFromSettings() async throws {
        let configurationDirectory = ScratchDirectory.active
        let data = try JSONSerialization.data(withJSONObject: [
            "context_distill": [
                "reference_expansion_max_bytes": 4096,
                "reference_expansion_max_ratio": 7,
            ],
        ])
        try data.write(to: configurationDirectory.appendingPathComponent("config.json"))
        #expect(RecallDistillation.referenceExpansionLimits(configurationDirectory: configurationDirectory)
            == ReferenceExpansionLimits(maxBytes: 4096, maxRatio: 7))

        let (kit, handle) = try await makeEstate()
        defer { Task { try? await kit.close(handle) } }
        let dispatcher = ToolDispatcher(kit: kit, handle: handle, environment: [:])
        #expect(dispatcher.referenceExpansionLimits == RecallDistillation.referenceExpansionLimits(
            configurationDirectory: MootProductIdentity.Storage.configurationDirectory))
    }

    @Test func injectedReferenceExpansionLimitsOverrideSettings() async throws {
        let (kit, handle) = try await makeEstate()
        defer { Task { try? await kit.close(handle) } }
        let limits = ReferenceExpansionLimits(maxBytes: 1, maxRatio: 1)
        let dispatcher = ToolDispatcher(kit: kit, handle: handle, environment: [:],
                                        referenceExpansionLimits: limits)
        #expect(dispatcher.referenceExpansionLimits == limits)
        #expect(dispatcher.registering(handle).referenceExpansionLimits == limits)
        #expect(dispatcher.withMonitoringControl(nil).referenceExpansionLimits == limits)
        #expect(dispatcher.registering(handle).withMonitoringControl(nil).referenceExpansionLimits == limits)
    }

    private func makeEstate() async throws -> (GeniusLocusKit, EstateHandle) {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "reference-expansion-limits")
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: pinnedCaptureInstant)
        let handle = try await kit.open(
            storage: storage, owner: owner, identityKeyStore: InMemoryEstateIdentityKeyStore(),
            now: pinnedCaptureInstant)
        return (kit, handle)
    }
}
