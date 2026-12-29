import GeniusLocusKit
import PersistenceKit
import Testing

@Suite("Receiver gate refusal", .serialized)
struct ReceiverGateRefusalTests {
    @Test("a gate-refused refresh is counted and the pass reaches the next row")
    func gateRefusedFactRefreshCountsRefusedAndPassReachesNextRow() async throws {
        let f = try await ReceiverGateRefusalFixture.make()
        let first: DerivationReceiverReport
        do {
            first = try await f.receiver.reconcileDerivedArtifacts(f.receiverHandle, now: ReceiverGateRefusalFixture.now,
                policies: f.policies)
        } catch {
            Issue.record("the pass must count the gate refusal and continue, not throw: \(error)")
            return
        }
        #expect(first.refused == 1)
        #expect(first.accepted == 1)
        let store = DerivationStore(storage: f.storage)
        #expect(try await store.accepted(workKey: f.refreshed.workKey)?.resultID == f.original.resultID)
        #expect(try await store.accepted(workKey: f.empty.workKey)?.resultID == f.empty.resultID)
        let end = try await f.receiver.reconcileDerivedArtifacts(f.receiverHandle, now: ReceiverGateRefusalFixture.now,
            policies: f.policies)
        #expect(end.scanned == 0)
        let lap = try await f.receiver.reconcileDerivedArtifacts(f.receiverHandle, now: ReceiverGateRefusalFixture.now,
            policies: f.policies)
        #expect(lap.refused == 1)
        #expect(try await store.accepted(workKey: f.refreshed.workKey)?.resultID == f.original.resultID)
        try await f.producer.close(f.producerHandle)
        try await f.receiver.close(f.receiverHandle)
    }

    @Test("a storage failure inside the refresh ends the pass and holds the cursor")
    func storageFailureEndsThePassAndHoldsTheCursor() async throws {
        let f = try await ReceiverGateRefusalFixture.make()
        let pending = try await f.storage.rowStore.count(table: "derivation_results", where: nil)
        try #require(pending >= 3)
        f.gate.failResultWrites(true)
        await #expect(throws: StorageError.appendOnlyViolation(table: "derivation_results")) {
            _ = try await f.receiver.reconcileDerivedArtifacts(f.receiverHandle, now: ReceiverGateRefusalFixture.now,
                policies: f.policies)
        }
        f.gate.failResultWrites(false)
        let retry = try await f.receiver.reconcileDerivedArtifacts(f.receiverHandle, now: ReceiverGateRefusalFixture.now,
            policies: f.policies)
        #expect(retry.scanned == pending)
        #expect(retry.refused == 1)
        #expect(retry.accepted == 1)
        #expect(try await DerivationStore(storage: f.storage).accepted(workKey: f.empty.workKey)?.resultID == f.empty.resultID)
        let end = try await f.receiver.reconcileDerivedArtifacts(f.receiverHandle, now: ReceiverGateRefusalFixture.now,
            policies: f.policies)
        #expect(end.scanned == 0)
        try await f.producer.close(f.producerHandle)
        try await f.receiver.close(f.receiverHandle)
    }
}
