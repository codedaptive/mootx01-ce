// ExpungeFenceTests+EnqueueTransaction.swift: expunge fence tests of the fence check inside the enqueue transaction.

import Testing
import Foundation
@testable import ConvergenceKitFederation
import ConvergenceKit
import SubstrateTypes
import PersistenceKit
import PersistenceKitInMemory

extension FederationExpungeFenceTests {

    // MARK: Enqueue transaction

    @Test func expunge_fence_check_shares_append_transaction() async throws {
        let storage = try await makeStorage()
        let key = UUID()
        let latch = ExpungeFenceLatch()
        // Holds the observer's first outbox read, which runs inside its enqueue transaction.
        let gate = RowOpProbeStorage.Gate(
            on: RowOpProbeStorage.Call(table: outboxTable, op: .query), anyOp: true,
            when: { latch.isTripped })
        let probe = RowOpProbeStorage(base: storage, gate: gate)
        let engine = FederationSyncEngine(relay: ExpungeFenceRelay())
        try await engine.enable(manifest: manifest(policy: .fieldLevelLWW), storage: probe)
        latch.trip()
        try await writeItem(probe, id: key, note: "racing")
        await gate.waitUntilReached()                   // the enqueue transaction is open at its append
        let erasure = Task { try await expunge(storage, keys: [key]) }
        gate.open()
        let outcome = try await erasure.value
        try await engine.disable()

        try expectAppendTransaction(probe.log.observations, metadataTables: [
            FederationStateActor.fedSyncMetaTable, FederationStateActor.fedSyncMetaColsTable,
        ])
        #expect(outcome.dropped == 1, "the erasure runs after the enqueue commits, so it drops that entry")
        #expect(try await queuedKeys(storage).isEmpty)
        #expect(try await fencedKeys(storage) == [key])
    }

    @Test(arguments: [false, true])
    func expunge_fence_direct_append_cannot_bypass(viaTransaction: Bool) async throws {
        let storage = try await makeStorage()
        let key = UUID()
        #expect(try await fence(storage, keys: [key]) == 1)
        let probe = RowOpProbeStorage(base: storage)
        try await appendEntry(try queuedEntry(key: key), to: probe, viaTransaction: viaTransaction)
        #expect(try await queuedKeys(storage).isEmpty, "a fenced key is appended by neither overload")
        #expect(try await FedOutboxStore.count(from: storage, table: outboxTable) == 0)
        let blocked = probe.log.observations.filter { $0.call.table == fenceTable }
        try #require(!blocked.isEmpty)
        for read in blocked {
            #expect(read.transactionID != nil)
            if case .serializable? = read.isolation {} else { Issue.record("blocked append must check in a serializable transaction") }
        }
        let mark = probe.log.observations.count
        let controlKey = UUID()
        try await appendEntry(try queuedEntry(key: controlKey), to: probe, viaTransaction: viaTransaction)
        try expectAppendTransaction(Array(probe.log.observations.dropFirst(mark)))
        #expect(try await queuedKeys(storage) == [controlKey])
    }
}
