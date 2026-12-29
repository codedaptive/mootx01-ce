// MiniLLMSubjectProducerIntegrationTests.swift
//
// The Apple subject rider's enablement gate against a real opened estate:
// enabling the rider is refused when the on-device model is unavailable.

import Testing
import Foundation
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import GeniusLocusKit
import GeniusLocusKitTestSupport

#if canImport(FoundationModels)
import FoundationModels

@Suite("MiniLLM subject rider — enablement on an estate")
struct MiniLLMSubjectProducerIntegrationTests {
    @Test(.enabled(if: !miniLLMModelAvailable,
                   "requires an unavailable on-device model to exercise enablement refusal"))
    func enableRefusesWhenModelUnavailable() async throws {
        let kit = GeniusLocusKit()
        let storage = InMemoryStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .inMemory))
        let creds = OwnerCredentials(ownerIdentifier: "minillm-enable")
        _ = try await LocusKit.Estate.create(storage: storage, owner: creds, now: factOffNow)
        let handle = try await kit.open(
            storage: storage, owner: creds,
            identityKeyStore: InMemoryEstateIdentityKeyStore(), now: factOffNow)
        defer { Task { try? await kit.close(handle) } }
        await #expect(throws: GeniusLocusKitError.self) {
            try await kit.enableAppleSubjectRider(for: handle)
        }
    }
}
#endif
