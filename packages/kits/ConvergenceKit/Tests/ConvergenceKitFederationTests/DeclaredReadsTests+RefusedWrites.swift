// DeclaredReadsTests: a refused peer persist or outbox confirm fails the call and reports nothing done.

import Testing
import Foundation
@testable import ConvergenceKitFederation
@testable import ConvergenceKit
import SubstrateTypes
import PersistenceKit

extension DeclaredReadsTests {
    /// A pairing whose `_fed_peers` write is refused on the proposer's storage
    /// throws the storage's refusal and registers nothing on the proposer: no
    /// peer in memory, no `peerConnected` event, no `_fed_peers` row. Both
    /// engines are enabled on one relay and the handshake is valid; the
    /// accepter's storage accepts its own persist, so the throw can only come
    /// from the proposer's leg (`verifyAndRegisterAcceptance`). The subscriber
    /// is attached on the engine actor directly, so it is in place before the
    /// pair; `disable` finishes it, so reading it to its end needs no wait.
    @Test("a refused peer persist fails pairing and registers nothing")
    func pairPersistFailureThrowsAndRegistersNothing() async throws {
        let relay = FederationRelay()
        let proposer = FederationSyncEngine(relay: relay), accepter = FederationSyncEngine(relay: relay)
        let itemsManifest = manifest([SyncedTable(name: "items", primaryKeyColumn: "id")])
        let raw = try await makeRaw()
        let persist = RowOpProbeStorage.Call(table: FederationStateActor.fedPeersTable, op: .upsert)
        let probe = RowOpProbeStorage(base: raw, refusing: [persist])
        try await proposer.enable(manifest: itemsManifest, storage: probe)
        try await accepter.enable(manifest: itemsManifest, storage: try await makeRaw())
        let (events, continuation) = AsyncStream<SyncEvent>.makeStream(bufferingPolicy: .bufferingOldest(256))
        await proposer.stateActor.attachSubscriber(continuation)

        var thrown: (any Error)?
        do {
            try await proposer.pair(with: accepter, family: HyperplaneFamilySpec(seed: 0x5197_0D))
        } catch {
            thrown = error
        }
        #expect(thrown.map(RowOpProbeStorage.isProbeRefusal) == true,
                "the refused _fed_peers persist fails pairing: \(String(describing: thrown))")
        #expect(probe.log.calls(on: FederationStateActor.fedPeersTable).contains(persist),
                "pairing reached the refused _fed_peers upsert")
        #expect(await proposer.stateActor.peers.isEmpty, "no peer is registered in memory")
        #expect(try await raw.rowStore.count(table: FederationStateActor.fedPeersTable, where: nil) == 0,
                "no _fed_peers row is written")

        try await proposer.disable()
        var connected: [SyncEvent] = []
        for await event in events {
            if case .peerConnected = event { connected.append(event) }
        }
        #expect(connected.isEmpty, "no peerConnected is emitted: \(connected)")
        try await accepter.disable()
    }

    /// A push whose outbox confirm (the `_fed_outbox` delete after relay
    /// delivery) is refused throws the storage's refusal and reports no
    /// completed push: no `pushCompleted` event, `lastPushAt` unchanged. The
    /// entry stays in the outbox; the peer already holds the envelope, and
    /// LWW absorbs the re-delivery. Exactly one entry is planted for one row
    /// key, so the coalescing delete in `FedOutboxStore.append` never runs and
    /// the confirm is the only `_fed_outbox` delete. The subscriber is
    /// attached on the engine actor before the push; `disable` finishes it.
    @Test("a refused outbox confirm fails the push without a receipt or event")
    func pushConfirmFailureThrowsWithoutReceiptOrEvent() async throws {
        let relay = FederationRelay()
        let sender = FederationSyncEngine(relay: relay), receiver = FederationSyncEngine(relay: relay)
        let itemsManifest = manifest([SyncedTable(name: "items", primaryKeyColumn: "id")])
        let raw = try await makeRaw()
        let confirm = RowOpProbeStorage.Call(table: FederationSyncEngine.outboxTable, op: .delete)
        let probe = RowOpProbeStorage(base: raw, refusing: [confirm])
        try await sender.enable(manifest: itemsManifest, storage: probe)
        try await receiver.enable(manifest: itemsManifest, storage: try await makeRaw())
        try await sender.pair(with: receiver, family: HyperplaneFamilySpec(seed: 0x5197_0E))

        let rowID = UUID()
        let planted = record(rowID, note: "once", at: 1000)
        try await FedOutboxStore.append(entry: FedOutboxEntry(
            id: UUID(), tableName: "items", rowKey: rowID.uuidString,
            hlcWireBytes: Data(planted.hlc.asHLC.wireBytes), payload: try JSONEncoder().encode(planted),
            enqueuedAt: "2026-01-01T00:00:00Z"), to: raw, table: FederationSyncEngine.outboxTable)
        #expect(try await raw.rowStore.count(table: FederationSyncEngine.outboxTable, where: nil) == 1,
                "one outbox entry")
        let before = await sender.stateActor.lastPushAt
        let (events, continuation) = AsyncStream<SyncEvent>.makeStream(bufferingPolicy: .bufferingOldest(256))
        await sender.stateActor.attachSubscriber(continuation)
        let mark = probe.log.calls.count

        var thrown: (any Error)?
        do {
            _ = try await sender.push()
        } catch {
            thrown = error
        }
        #expect(thrown.map(RowOpProbeStorage.isProbeRefusal) == true,
                "the refused outbox confirm fails the push: \(String(describing: thrown))")
        #expect(probe.log.calls(on: FederationSyncEngine.outboxTable, after: mark).contains(confirm),
                "push reached the refused _fed_outbox delete")
        #expect(before == nil, "no push had completed before")
        #expect(await sender.stateActor.lastPushAt == before, "lastPushAt is unchanged")
        #expect(try await raw.rowStore.count(table: FederationSyncEngine.outboxTable, where: nil) == 1,
                "the entry is retained")
        #expect(try await receiver.pull().pulled == 1, "the peer received the envelope before the confirm")

        try await sender.disable()
        var completed: [SyncEvent] = []
        for await event in events {
            if case .pushCompleted = event { completed.append(event) }
        }
        #expect(completed.isEmpty, "no pushCompleted is emitted: \(completed)")
        try await receiver.disable()
    }
}
