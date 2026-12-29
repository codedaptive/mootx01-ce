// EstateManifestPolicyStoreTests.swift
//
// Manifest-backed daemon persistence through a live estate: the dreaming policy
// store persists daemon cycle state THROUGH the public substrate interface
// (`kit.meta(in:key:)` reads, `kit.setMeta(in:key:value:)` writes). The in-memory
// manifest cases are in Tests/NeuronKitTests/EstateManifestPolicyStoreTests.swift.
// Cross-restart durability of the underlying manifest table is proven separately by
// LocusKit's EstateTests reopen test.

import Foundation
import Testing
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import SubstrateTypes
@testable import NeuronKit

@Suite("EstateManifestPolicyStore — manifest-backed daemon persistence")
struct EstateManifestPolicyStoreTests {

    private func makeKit() async throws -> (GeniusLocusKit, EstateHandle) {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "manifest-store-test")
        let config = EstateConfiguration(estateID: UUID(), backend: .inMemory)
        let storage = InMemoryStorage(configuration: config)
        let now = Date(timeIntervalSince1970: 1_700_000_000)
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: now)
        let handle = try await kit.open(storage: storage, owner: owner, now: now)
        return (kit, handle)
    }

    // slow: run alone, it awaits the process's one-time EideticLib FDC load (EstateFDCWarmup, about 55 s on 2026-11-08) before its live estate opens
    // One manifest round trip uses a live estate.
    @Test("Dreaming daemon state round-trips through the estate manifest")
    func dreamingDaemonStateRoundTrip() async throws {
        try await withWarmSharedEstateLock {
            let (kit, handle) = try await makeKit()
            let store = EstateManifestDreamingPolicyStore(handle: handle, kit: kit)

            #expect(try await store.loadDaemonState() == nil)

            let state = DreamingDaemonState(
                lastTickAt: Date(timeIntervalSince1970: 1_700_000_000),
                proposedKeys: ["a|b", "c|d"],
                lastReindexVocab: 1_234,
                consolidated: ["a|b": 0.88, "c|d": 0.42],
                cycleCount: 7)
            try await store.saveDaemonState(state)
            #expect(try await store.loadDaemonState() == state)
        }
    }
}
