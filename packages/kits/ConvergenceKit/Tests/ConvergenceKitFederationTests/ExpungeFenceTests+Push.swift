// ExpungeFenceTests+Push.swift: expunge fence tests of the push filter over mixed batches, several peers and send failures.

import Testing
import Foundation
@testable import ConvergenceKitFederation
import ConvergenceKit
import SubstrateTypes
import PersistenceKit
import PersistenceKitInMemory

extension FederationExpungeFenceTests {

    // MARK: Push

    @Test func expunge_fence_mixed_batch_preserves_survivors() async throws {
        let storage = try await makeStorage()
        let peerStorage = try await makeStorage()
        let relay = ExpungeFenceRelay()
        let peer = FederationSyncEngine(relay: relay)
        try await peer.enable(manifest: manifest(), storage: peerStorage)
        let peerKey = await peer.stateActor.localIdentity.publicKey
        let fenced = UUID(), first = UUID(), second = UUID()
        try await queuedEntry(key: fenced, time: 1_000).appendTo(storage)
        try await queuedEntry(key: first, time: 1_001).appendTo(storage)
        try await queuedEntry(key: second, time: 1_002).appendTo(storage)
        // Fence only: the queued row stays, so the push has to filter and delete it.
        #expect(try await fence(storage, keys: [fenced]) == 1)

        let sender = FederationSyncEngine(relay: relay)
        try await sender.enable(manifest: manifest(), storage: storage)
        try await sender.pair(with: peer, family: HyperplaneFamilySpec(seed: 0x5259_0014))
        let receipt = try await sender.push()

        #expect(receipt.pushed == 2)
        #expect(sentRecords(relay, to: peerKey).map { $0.map(\.rowKey) } == [[first, second]],
                "the survivors are re-signed and sent in their batch order, the fenced record is not")
        #expect(try await queuedKeys(storage).isEmpty, "the fenced row is deleted and the survivors are confirmed")
        try await sender.disable()
        try await peer.disable()
    }

    @Test func expunge_fence_all_filtered_completes_once() async throws {
        let storage = try await makeStorage()
        let relay = ExpungeFenceRelay()
        let peer = FederationSyncEngine(relay: relay)
        try await peer.enable(manifest: manifest(), storage: try await makeStorage())
        let key = UUID()
        try await queuedEntry(key: key).appendTo(storage)
        #expect(try await fence(storage, keys: [key]) == 1)

        let sender = FederationSyncEngine(relay: relay)
        try await sender.enable(manifest: manifest(), storage: storage)
        try await sender.pair(with: peer, family: HyperplaneFamilySpec(seed: 0x5259_0015))
        let (events, continuation) = AsyncStream<SyncEvent>.makeStream()
        await sender.stateActor.attachSubscriber(continuation)
        let started = Date()
        let receipt = try await sender.push()
        let finished = Date()

        #expect(receipt.pushed == 0 && receipt.pulled == 0 && receipt.conflicts == 0)
        #expect(receipt.timestamp >= started && receipt.timestamp <= finished)
        if case .enabled(_, let lastPushAt, _) = await sender.state {
            #expect(lastPushAt == receipt.timestamp)
        } else {
            Issue.record("sender must remain enabled")
        }
        #expect(relay.sentEnvelopes.isEmpty, "a batch filtered to nothing sends no envelope")
        #expect(try await queuedKeys(storage).isEmpty)
        try await sender.disable()
        var completed: [SyncReceipt] = []
        for await event in events {
            if case .pushCompleted(let value) = event { completed.append(value) }
        }
        #expect(completed.count == 1, "a push whose batch is filtered to nothing completes exactly once")
        try await peer.disable()
    }

    @Test func expunge_fence_is_scoped_by_table() async throws {
        let storage = try await makeStorage()
        let relay = ExpungeFenceRelay()
        let peer = FederationSyncEngine(relay: relay)
        try await peer.enable(manifest: manifest(tables: ["items", "other"]), storage: try await makeStorage())
        let peerKey = await peer.stateActor.localIdentity.publicKey
        let key = UUID()
        try await queuedEntry(table: "items", key: key).appendTo(storage)
        try await queuedEntry(table: "other", key: key).appendTo(storage)
        #expect(try await fence(storage, table: "items", keys: [key]) == 1)

        let sender = FederationSyncEngine(relay: relay)
        try await sender.enable(manifest: manifest(tables: ["items", "other"]), storage: storage)
        try await sender.pair(with: peer, family: HyperplaneFamilySpec(seed: 0x5259_0016))
        #expect(try await sender.push().pushed == 1)

        #expect(sentRecords(relay, to: peerKey).map { $0.map(\.table) } == [["other"]],
                "only the unfenced table's record is sent")
        #expect(try await queuedKeys(storage).isEmpty)
        try await sender.disable()
        try await peer.disable()
    }

    @Test func expunge_fence_before_commit_send_is_permitted() async throws {
        let storage = try await makeStorage()
        let peerStorage = try await makeStorage()
        let relay = ExpungeFenceRelay()
        let peer = FederationSyncEngine(relay: relay)
        try await peer.enable(manifest: manifest(), storage: peerStorage)
        let key = UUID()
        try await queuedEntry(key: key).appendTo(storage)

        let sender = FederationSyncEngine(relay: relay)
        try await sender.enable(manifest: manifest(), storage: storage)
        try await sender.pair(with: peer, family: HyperplaneFamilySpec(seed: 0x5259_0019))
        #expect(try await sender.push().pushed == 1)                 // the final read precedes the erasure

        let erasure = try await expunge(storage, keys: [key])
        #expect(erasure.fenced == 1)
        _ = try await peer.pull()
        #expect(try await rowNote(peerStorage, id: key) == "queued",
                "a send made before the commit is not recalled")
        #expect(try await queuedKeys(storage).isEmpty)
        try await sender.disable()
        try await peer.disable()
    }

    @Test func expunge_fence_commit_between_peer_handoffs() async throws {
        let storage = try await makeStorage()
        let relay = ExpungeFenceRelay()
        let first = FederationSyncEngine(relay: relay)
        try await first.enable(manifest: manifest(), storage: try await makeStorage())
        let second = FederationSyncEngine(relay: relay)
        try await second.enable(manifest: manifest(), storage: try await makeStorage())
        let firstKey = await first.stateActor.localIdentity.publicKey
        let secondKey = await second.stateActor.localIdentity.publicKey
        let erased = UUID(), kept = UUID()
        try await queuedEntry(key: erased, time: 1_000).appendTo(storage)
        try await queuedEntry(key: kept, time: 1_001).appendTo(storage)

        // Holds the first fence read after the first handoff: the second peer's re-check.
        let gate = RowOpProbeStorage.Gate(
            on: RowOpProbeStorage.Call(table: fenceTable, op: .query), anyOp: true,
            when: { relay.sentCount >= 1 })
        let sender = FederationSyncEngine(relay: relay)
        try await sender.enable(manifest: manifest(), storage: RowOpProbeStorage(base: storage, gate: gate))
        try await sender.pair(with: first, family: HyperplaneFamilySpec(seed: 0x5259_0020))
        try await sender.pair(with: second, family: HyperplaneFamilySpec(seed: 0x5259_0020))

        let push = Task { try await sender.push() }
        // A push that never reaches the gate ends the wait, so the assertions below report it.
        let watcher = Task {
            _ = try? await push.value
            gate.abandonWait()
        }
        await gate.waitUntilReached()
        _ = try await fence(storage, keys: [erased])     // the erasure commits between the two handoffs
        gate.open()
        let receipt = try await push.value
        await watcher.value

        #expect(receipt.pushed == 2, "a record counts once for the peers that accepted it")
        #expect(sentRecords(relay, to: firstKey).map { $0.map(\.rowKey) } == [[erased, kept]],
                "the first handoff ran before the commit and still carries the erased key")
        #expect(sentRecords(relay, to: secondKey).map { $0.map(\.rowKey) } == [[kept]],
                "the second handoff is filtered after the commit and re-signed")
        #expect(try await queuedKeys(storage).isEmpty)
        try await sender.disable()
        try await first.disable()
        try await second.disable()
    }

    @Test(arguments: [0, 1, 2])
    func expunge_fence_mixed_batch_failure_preserves_survivors(acceptanceMask: Int) async throws {
        let storage = try await makeStorage()
        let relay = ExpungeFenceRelay()
        let sender = FederationSyncEngine(relay: relay)
        try await sender.enable(manifest: manifest(), storage: storage)
        let first = FederationSyncEngine(relay: relay), second = FederationSyncEngine(relay: relay)
        try await first.enable(manifest: manifest(), storage: try await makeStorage())
        try await second.enable(manifest: manifest(), storage: try await makeStorage())
        try await sender.pair(with: first, family: HyperplaneFamilySpec(seed: 0x5259_0021))
        try await sender.pair(with: second, family: HyperplaneFamilySpec(seed: 0x5259_0021))
        let firstKey = await first.identity.publicKey, secondKey = await second.identity.publicKey
        relay.failSends(to: Set([(firstKey, 1), (secondKey, 2)].compactMap {
            acceptanceMask & $0.1 == 0 ? $0.0 : nil
        }))
        let erased = UUID(), keptA = UUID(), keptB = UUID()
        let erasedEntry = try queuedEntry(key: erased, time: 1_000)
        let survivors = [try queuedEntry(key: keptA, time: 1_001), try queuedEntry(key: keptB, time: 1_002)]
        for entry in [erasedEntry] + survivors { try await entry.appendTo(storage) }
        #expect(try await fence(storage, keys: [erased]) == 1)

        let receipt = try await sender.push()
        #expect(receipt.pushed == (acceptanceMask == 0 ? 0 : 2))
        #expect(relay.attempts.count == 2)
        for attempt in relay.attempts {
            let records = try #require(verifiedRecords(attempt.envelope))
            #expect(records.map(\.rowKey) == [keptA, keptB])
        }
        let retained = try await FedOutboxStore.readBatch(from: storage, table: outboxTable)
        #expect(Set(retained.map(\.id)) == Set(survivors.map(\.id)),
                "any failed peer retains the surviving batch, but never the fenced entry")
        #expect(!retained.contains { $0.id == erasedEntry.id })
        relay.failSends(to: [])
        #expect(try await sender.push().pushed == 2)
        #expect(try await queuedKeys(storage).isEmpty)
        try await sender.disable(); try await first.disable(); try await second.disable()
    }

    @Test(arguments: [0, 1, 2])
    func expunge_fence_commit_between_peer_handoffs_with_failure(acceptanceMask: Int) async throws {
        let storage = try await makeStorage()
        let relay = ExpungeFenceRelay()
        let first = FederationSyncEngine(relay: relay), second = FederationSyncEngine(relay: relay)
        try await first.enable(manifest: manifest(), storage: try await makeStorage())
        try await second.enable(manifest: manifest(), storage: try await makeStorage())
        let firstKey = await first.identity.publicKey, secondKey = await second.identity.publicKey
        let gate = RowOpProbeStorage.Gate(on: .init(table: fenceTable, op: .query), anyOp: true,
                                         when: { relay.attempts.count >= 1 })
        let sender = FederationSyncEngine(relay: relay)
        try await sender.enable(manifest: manifest(), storage: RowOpProbeStorage(base: storage, gate: gate))
        try await sender.pair(with: first, family: HyperplaneFamilySpec(seed: 0x5259_0022))
        try await sender.pair(with: second, family: HyperplaneFamilySpec(seed: 0x5259_0022))
        relay.failSends(to: Set([(firstKey, 1), (secondKey, 2)].compactMap {
            acceptanceMask & $0.1 == 0 ? $0.0 : nil
        }))
        let erased = UUID(), kept = UUID()
        let erasedEntry = try queuedEntry(key: erased, time: 1_000)
        let survivor = try queuedEntry(key: kept, time: 1_001)
        try await erasedEntry.appendTo(storage); try await survivor.appendTo(storage)
        let push = Task { try await sender.push() }
        let watcher = Task { _ = try? await push.value; gate.abandonWait() }
        await gate.waitUntilReached()
        #expect(try await fence(storage, keys: [erased]) == 1)
        gate.open()
        let receipt = try await push.value
        await watcher.value
        let expected = acceptanceMask & 1 != 0 ? 2 : (acceptanceMask & 2 != 0 ? 1 : 0)
        #expect(receipt.pushed == expected, "accepted entry IDs are unioned even if a later handoff fences one")
        let attempts = relay.attempts
        try #require(attempts.count == 2)
        #expect(attempts.map(\.recipient) == [firstKey, secondKey])
        #expect(try #require(verifiedRecords(attempts[0].envelope)).map(\.rowKey) == [erased, kept])
        #expect(try #require(verifiedRecords(attempts[1].envelope)).map(\.rowKey) == [kept])
        #expect(sentRecords(relay, to: firstKey).count == (acceptanceMask & 1 == 0 ? 0 : 1))
        #expect(sentRecords(relay, to: secondKey).count == (acceptanceMask & 2 == 0 ? 0 : 1))
        let retained = try await FedOutboxStore.readBatch(from: storage, table: outboxTable)
        #expect(retained.map(\.id) == [survivor.id], "the purge is independent of either send failure")
        #expect(!retained.contains { $0.id == erasedEntry.id })
        relay.failSends(to: [])
        #expect(try await sender.push().pushed == 1)
        #expect(try await queuedKeys(storage).isEmpty)
        try await sender.disable(); try await first.disable(); try await second.disable()
    }
}
