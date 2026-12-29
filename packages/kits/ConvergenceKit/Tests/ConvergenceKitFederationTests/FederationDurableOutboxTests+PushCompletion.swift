// FederationDurableOutboxTests: when a push counts records and reports a completed cycle.

import Testing
import Foundation
@testable import ConvergenceKitFederation
import ConvergenceKit
import SubstrateTypes
import PersistenceKit

extension FederationDurableOutboxTests {
    /// A paired push completes even when no queued payload can be decoded.
    @Test(arguments: [0, 1])
    func paired_empty_batch_completes_push(malformedEntries: Int) async throws {
        let storageA = try await makeStorage()
        let relay = SendRecordingRelay()
        let sender = FederationSyncEngine(relay: relay)
        let peer = FederationSyncEngine(relay: relay)
        try await sender.enable(manifest: makeManifest(), storage: storageA)
        try await peer.enable(manifest: makeManifest(), storage: try await makeStorage())
        try await sender.pair(with: peer, family: HyperplaneFamilySpec(seed: 42))
        if malformedEntries == 1 {
            try await FedOutboxStore.append(entry: FedOutboxEntry(
                id: UUID(), tableName: "items", rowKey: UUID().uuidString,
                hlcWireBytes: Data(HLC(physicalTime: 1000, logicalCount: 0, nodeID: 1).wireBytes),
                payload: Data("not JSON".utf8), enqueuedAt: "2026-01-01T00:00:00Z"
            ), to: storageA, table: fedOutboxTableName)
        }
        #expect(try await outboxCount(storageA) == malformedEntries)
        let (events, continuation) = AsyncStream<SyncEvent>.makeStream()
        // Actor attachment avoids racing the facade's asynchronous subscription.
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
        #expect(relay.sentPayloads.isEmpty, "an empty batch sends no envelope")
        #expect(try await outboxCount(storageA) == malformedEntries, "skipped entries stay queued")
        try await sender.disable()
        var completed: [SyncReceipt] = []
        for await event in events {
            if case .pushCompleted(let value) = event { completed.append(value) }
        }
        #expect(completed.count == 1, "a paired empty push emits exactly one completion")
        for value in completed {
            #expect(value.pushed == receipt.pushed && value.pulled == receipt.pulled)
            #expect(value.conflicts == receipt.conflicts && value.timestamp == receipt.timestamp)
        }
        try await peer.disable()
    }

    /// Without pairing, push is a no-op rather than a completed cycle.
    @Test
    func no_peers_push_does_not_complete() async throws {
        let relay = SendRecordingRelay()
        let sender = FederationSyncEngine(relay: relay)
        try await sender.enable(manifest: makeManifest(), storage: try await makeStorage())
        let (events, continuation) = AsyncStream<SyncEvent>.makeStream()
        await sender.stateActor.attachSubscriber(continuation)
        #expect(try await sender.push().pushed == 0)
        if case .enabled(_, let lastPushAt, _) = await sender.state {
            #expect(lastPushAt == nil)
        } else {
            Issue.record("sender must remain enabled")
        }
        #expect(relay.sentPayloads.isEmpty)
        try await sender.disable()
        var completionCount = 0
        for await event in events {
            if case .pushCompleted = event { completionCount += 1 }
        }
        #expect(completionCount == 0)
    }

    /// Count records once on any acceptance; confirm only on unanimous acceptance.
    @Test(arguments: [0, 1, 2, 3])
    func pushed_counts_records_accepted_by_any_peer(acceptanceMask: Int) async throws {
        let relay = SendRecordingRelay()
        let storage = try await makeStorage()
        let sender = FederationSyncEngine(relay: relay)
        let first = FederationSyncEngine(relay: relay)
        let second = FederationSyncEngine(relay: relay)
        try await sender.enable(manifest: makeManifest(), storage: storage)
        try await first.enable(manifest: makeManifest(), storage: try await makeStorage())
        try await second.enable(manifest: makeManifest(), storage: try await makeStorage())
        let family = HyperplaneFamilySpec(seed: 42)
        try await sender.pair(with: first, family: family)
        try await sender.pair(with: second, family: family)
        let recipients = [await first.stateActor.localIdentity.publicKey,
                          await second.stateActor.localIdentity.publicKey]
        relay.failSends(to: Set(recipients.enumerated().compactMap { index, key in
            acceptanceMask & (1 << index) == 0 ? key : nil
        }))
        for time in Int64(1000)...1001 {
            let id = UUID()
            let hlc = HLC(physicalTime: time, logicalCount: 0, nodeID: 1)
            let record = SyncRecord(table: "items", event: .insert, rowKey: id,
                values: SyncValueMap(["id": .uuid(id), "note": .text("batch")]),
                hlc: PackedHLC(hlc), schemaVersion: 1, kitID: "TestKit")
            try await FedOutboxStore.append(entry: FedOutboxEntry(
                id: UUID(), tableName: "items", rowKey: id.uuidString,
                hlcWireBytes: Data(hlc.wireBytes), payload: try JSONEncoder().encode(record),
                enqueuedAt: "2026-01-01T00:00:00Z"
            ), to: storage, table: fedOutboxTableName)
        }
        #expect(try await outboxCount(storage) == 2)
        let (events, continuation) = AsyncStream<SyncEvent>.makeStream()
        await sender.stateActor.attachSubscriber(continuation)
        let receipt = try await sender.push()
        #expect(receipt.pushed == (acceptanceMask == 0 ? 0 : 2), "count records, not sends")
        #expect(relay.attemptedRecipients == recipients, "every peer is attempted despite failures")
        #expect(relay.sentPayloads.count == acceptanceMask.nonzeroBitCount)
        for payload in relay.sentPayloads {
            #expect(try JSONDecoder().decode([SyncRecord].self, from: payload).count == 2)
        }
        #expect(try await outboxCount(storage) == (acceptanceMask == 3 ? 0 : 2),
                "any failure retains the complete batch")
        if case .enabled(_, let lastPushAt, _) = await sender.state {
            #expect(lastPushAt == receipt.timestamp)
        } else {
            Issue.record("sender must remain enabled")
        }
        try await sender.disable()
        var completions: [SyncReceipt] = []
        for await event in events {
            if case .pushCompleted(let value) = event { completions.append(value) }
        }
        #expect(completions.count == 1)
        for value in completions {
            #expect(value.pushed == receipt.pushed && value.timestamp == receipt.timestamp)
        }
        try await first.disable()
        try await second.disable()
    }
}
