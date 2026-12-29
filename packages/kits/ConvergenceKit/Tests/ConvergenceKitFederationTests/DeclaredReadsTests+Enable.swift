// DeclaredReadsTests: a failed enable keeps nothing, and a pairing made while enable is suspended is kept.

import Testing
import Foundation
@testable import ConvergenceKitFederation
@testable import ConvergenceKit
import SubstrateTypes
import PersistenceKit

extension DeclaredReadsTests {
    /// What a failed enable must leave on the Federation engine: no storage
    /// handle, no manifest, no relay, no observer task, and not enabled.
    private func expectNothingLeft(by engine: FederationSyncEngine, _ label: String) async {
        let actor = engine.stateActor
        #expect(await actor.storage == nil, "\(label): no storage handle is kept")
        #expect(await actor.manifest == nil, "\(label): no manifest is kept")
        #expect(await actor.relay == nil, "\(label): no relay is kept")
        #expect(await actor.observerTasks.isEmpty, "\(label): no observer task is running")
        #expect(await actor.isEnabled == false, "\(label): the engine is not enabled")
    }

    /// Enable fails when the skew queue cannot be read; it never reads as an
    /// empty queue.
    @Test("enable fails when the skew drain is unreadable")
    func enableFailsWhenSkewDrainIsUnreadable() async throws {
        let raw = try await makeRaw()
        try await FederationStateActor.ensureFedSyncMetaTable(storage: raw)
        let probe = RowOpProbeStorage(base: raw, refusing: [
            .init(table: FederationStateActor.fedPendingSkewTable, op: .query)])
        let engine = FederationSyncEngine()

        var thrown: (any Error)?
        do {
            try await engine.enable(manifest: manifest([SyncedTable(name: "items", primaryKeyColumn: "id")]),
                                    storage: probe)
        } catch {
            thrown = error
        }
        #expect(thrown.map(RowOpProbeStorage.isProbeRefusal) == true,
                "the refused skew drain fails enable: \(String(describing: thrown))")
        await #expect(throws: SyncError.notEnabled) { try await engine.pull() }
        await expectNothingLeft(by: engine, "unreadable skew drain")
    }

    /// Enable fails when the stored pairings cannot be read; they never read
    /// as "no peers".
    @Test("enable fails when the peer reload is unreadable")
    func enableFailsWhenPeerReloadIsUnreadable() async throws {
        let raw = try await makeRaw()
        try await FederationStateActor.ensureFedSyncMetaTable(storage: raw)
        let probe = RowOpProbeStorage(base: raw, refusing: [
            .init(table: FederationStateActor.fedPeersTable, op: .query)])
        let engine = FederationSyncEngine()

        var thrown: (any Error)?
        do {
            try await engine.enable(manifest: manifest([SyncedTable(name: "items", primaryKeyColumn: "id")]),
                                    storage: probe)
        } catch {
            thrown = error
        }
        #expect(thrown.map(RowOpProbeStorage.isProbeRefusal) == true,
                "the refused peer reload fails enable: \(String(describing: thrown))")
        await #expect(throws: SyncError.notEnabled) { try await engine.pull() }
        await expectNothingLeft(by: engine, "unreadable peer reload")
    }

    /// An engine whose enable failed keeps no storage, manifest, relay or
    /// observer, so neither pairing leg writes `_fed_peers` on that storage.
    /// Failure points: side-table open, peer reload and held-record count.
    @Test("a failed enable leaves no storage for pairing")
    func failedEnableLeavesNoStorageForPairing() async throws {
        let failures: [(label: String, probe: RowOpProbeStorage)] = [
            ("open refused", RowOpProbeStorage(base: try await makeRaw(), refuseOpen: true)),
            ("peer reload refused", RowOpProbeStorage(base: try await makeRaw(), refusing: [
                .init(table: FederationStateActor.fedPeersTable, op: .query)])),
            ("held count refused", RowOpProbeStorage(base: try await makeRaw(), refusing: [
                .init(table: FederationStateActor.fedPendingSkewTable, op: .count)])),
        ]
        for (index, failure) in failures.enumerated() {
            let relay = FederationRelay()
            let failed = FederationSyncEngine(relay: relay), peer = FederationSyncEngine(relay: relay)
            let table = SyncedTable(name: "items", primaryKeyColumn: "id")
            await #expect(throws: StorageError.self, "\(failure.label): enable fails") {
                try await failed.enable(manifest: manifest([table]), storage: failure.probe)
            }
            await expectNothingLeft(by: failed, failure.label)
            try await peer.enable(manifest: manifest([table]), storage: try await makeRaw())
            let mark = failure.probe.log.calls.count

            // Accepter leg on the failed engine (acceptProposal), then proposer leg
            // (verifyAndRegisterAcceptance). Their outcomes are deliberately not asserted.
            do { try await peer.pair(with: failed, family: HyperplaneFamilySpec(seed: 0x5197_04 + UInt64(index))) } catch {}
            do { try await failed.pair(with: peer, family: HyperplaneFamilySpec(seed: 0x5197_08 + UInt64(index))) } catch {}

            let peerCalls = failure.probe.log.calls(on: FederationStateActor.fedPeersTable, after: mark)
            #expect(peerCalls.isEmpty,
                    "\(failure.label): pairing reaches no row operation on _fed_peers of the failed engine's storage: \(peerCalls)")
            try await peer.disable()
        }
    }

    /// A pairing that reaches the engine while `enable` is suspended after its
    /// identity load is persisted to `_fed_peers`, so it outlives `disable` and
    /// a restart. The probe holds `enable`'s skew-queue read (the first
    /// `_fed_pending_skew` query, after the peer reload) until the test opens
    /// it; the peer pairs in that window through the engine actor's
    /// reentrancy. Swift only: Rust `enable` is synchronous on `&mut self`, so
    /// nothing can pair with the engine while it runs.
    @Test("a pairing made while enable is suspended is persisted")
    func pairingDuringEnableIsPersisted() async throws {
        let relay = FederationRelay()
        let engine = FederationSyncEngine(relay: relay), peer = FederationSyncEngine(relay: relay)
        let itemsManifest = manifest([SyncedTable(name: "items", primaryKeyColumn: "id")])
        try await peer.enable(manifest: itemsManifest, storage: try await makeRaw())
        let raw = try await makeRaw()
        let gate = RowOpProbeStorage.Gate(on: .init(table: FederationStateActor.fedPendingSkewTable, op: .query))
        let probe = RowOpProbeStorage(base: raw, gate: gate)

        let enabling = Task { try await engine.enable(manifest: itemsManifest, storage: probe) }
        await gate.waitUntilReached()
        try await peer.pair(with: engine, family: HyperplaneFamilySpec(seed: 0x5197_0C))
        gate.open()
        try await enabling.value

        let peerKey = await peer.identity.publicKey
        let stored = try await raw.rowStore.query(table: FederationStateActor.fedPeersTable)
        let persisted = stored.contains { row in
            if case .blob(let key)? = row["public_key"] { return key == peerKey }
            return false
        }
        #expect(persisted, "the pairing made during enable is in _fed_peers (\(stored.count) row(s))")
        try await engine.disable(); try await peer.disable()
    }
}
