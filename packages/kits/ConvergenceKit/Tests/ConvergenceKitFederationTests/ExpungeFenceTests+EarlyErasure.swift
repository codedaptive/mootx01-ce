// ExpungeFenceTests+EarlyErasure.swift: expunge fence tests of an erasure that commits before its notification is handled, or after a batch is built.

import Testing
import Foundation
@testable import ConvergenceKitFederation
import ConvergenceKit
import SubstrateTypes
import PersistenceKit
import PersistenceKitInMemory

extension FederationExpungeFenceTests {

    // MARK: Erasure before the notification is handled

    @Test func expunge_fence_delayed_insert_is_never_queued_or_sent() async throws {
        let storage = try await makeStorage()
        let relay = ExpungeFenceRelay()
        let peer = FederationSyncEngine(relay: relay)
        try await peer.enable(manifest: manifest(), storage: try await makeStorage())
        let holder = ExpungeFenceAuthorizer(holdFirst: true)
        let sender = FederationSyncEngine(relay: relay)
        try await sender.enable(manifest: manifest(authorizer: holder), storage: storage)
        try await sender.pair(with: peer, family: HyperplaneFamilySpec(seed: 0x5259_0001))

        let key = UUID()
        try await writeItem(storage, id: key, note: "delayed")
        await holder.waitForCall()                      // the observer holds the insert before its enqueue
        _ = try await expunge(storage, keys: [key])     // the erasure commits while that insert is held
        holder.open()
        try await sender.disable()                      // the held observer finishes before disable returns

        #expect(try await fencedKeys(storage).contains(key))
        #expect(try await queuedKeys(storage).isEmpty, "the held insert is not appended after the erasure")

        let resumed = FederationSyncEngine(relay: relay)
        try await resumed.enable(manifest: manifest(), storage: storage)
        #expect(try await resumed.push().pushed == 0)
        #expect(relay.sentEnvelopes.isEmpty, "the held insert is never sent")
        try await resumed.disable()
        try await peer.disable()
    }

    @Test func expunge_fence_built_batch_is_filtered_after_authorization() async throws {
        let storage = try await makeStorage()
        let key = UUID()
        try await queuedEntry(key: key).appendTo(storage)
        let relay = ExpungeFenceRelay()
        let holder = ExpungeFenceAuthorizer(holdFirst: true)
        let sender = FederationSyncEngine(relay: relay)
        try await sender.enable(manifest: manifest(authorizer: holder), storage: storage)
        let peer = FederationSyncEngine(relay: relay)
        try await peer.enable(manifest: manifest(), storage: try await makeStorage())
        try await sender.pair(with: peer, family: HyperplaneFamilySpec(seed: 0x5259_0002))

        let push = Task { try await sender.push() }
        await holder.waitForCall()                       // the batch is read; its first entry is being authorized
        _ = try await expunge(storage, keys: [key])      // the erasure commits after the batch was built
        holder.open()
        let receipt = try await push.value

        #expect(receipt.pushed == 0)
        #expect(relay.sentEnvelopes.isEmpty, "the built batch is filtered before its handoff")
        #expect(try await queuedKeys(storage).isEmpty)
        try await sender.disable()
        try await peer.disable()
    }
}
