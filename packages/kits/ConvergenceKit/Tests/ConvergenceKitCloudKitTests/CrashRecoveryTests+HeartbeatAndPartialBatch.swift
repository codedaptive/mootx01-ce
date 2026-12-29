// CrashRecoveryTests+HeartbeatAndPartialBatch.swift
//
// Crash and kill recovery scenarios (4) and (5); (1) to (3) and the suite are in
// CrashRecoveryTests.swift, with the "simulated death" pattern they share.
//   (4) Die during slot heartbeat: fence verification on restart is correct, and push
//       recovers after re-enable.
//   (5) FaultInjector partial batch failure: failed entries keep an incremented
//       retry_count, are retried on the next push, and converge. Parked entries stay
//       parked across restart.

@testable import ConvergenceKitCloudKitTestSupport
import Testing
import Foundation
import CloudKit
import ConvergenceKit
import PersistenceKit
import SubstrateTypes
@testable import ConvergenceKit
@testable import ConvergenceKitCloudKit

extension CrashRecoveryTests {

    // MARK: - (4) Die during slot heartbeat

    /// The push path calls EpochFence.heartbeat before draining the outbox.
    /// If the process dies during the heartbeat (before or after the CAS write),
    /// the next restart re-enables the engine (re-claims a slot via SlotClaimOperation)
    /// and the subsequent push passes the epoch fence.
    ///
    /// Simulation: inject a whole-batch networkError on modifyRecords so that the
    /// first push() throws at the heartbeat or CAS stage (both use modifyRecords).
    /// Restart A. The fault is consumed. The next push succeeds; B gets the row.
    @Test("(4) crash during slot heartbeat — fence verification correct after restart")
    func crashDuringHeartbeatRecovery() async throws {
        let fixture = try await TwoEstateFixture.make()
        await fixture.detachAutomaticPush()
        let rowID = UUID()

        // Write on A (outbox entry created, not yet pushed).
        try await fixture.writeA(row: [
            "id": .uuid(rowID), "title": .text("heartbeat-crash"), "value": .int(7)
        ])

        // Inject a fault: next modifyRecords call throws (simulates process death
        // mid-heartbeat or mid-push CAS). The outbox entry remains intact (not confirmed).
        let injector = FaultInjector()
        await injector.enqueue(.networkError(detail: "simulated heartbeat crash"), for: .modifyRecords)
        await fixture.cloud.setFaults(injector)

        // Push throws (fault consumed). Outbox entry stays.
        do {
            _ = try await fixture.engineA.push()
            Issue.record("push must throw when networkError is injected")
        } catch {
            // Expected: transportFailure wrapping the networkError.
        }
        let outboxAfterFault = try await OutboxStore.readBatch(from: fixture.storageA)
        #expect(outboxAfterFault.count == 1, "outbox entry must survive failed push attempt")

        // Verify the fault is consumed (injector is empty now).
        #expect(await injector.isEmpty, "fault must have been consumed by the failed push")

        // Remove the injector so the fresh engine has a clean fake.
        await fixture.cloud.setFaults(nil)

        // Restart A: re-enables, re-claims slot, loads durable outbox leftover.
        let freshA = try await fixture.restartEngine(fixture.engineA, storage: fixture.storageA)

        // Verify outbox entry survived the restart.
        let outboxAfterRestart = try await OutboxStore.readBatch(from: fixture.storageA)
        #expect(outboxAfterRestart.count == 1, "outbox entry must survive restart after heartbeat crash")

        // Push with fresh engine — no fault, heartbeat passes, record delivered.
        let pushResult = try await freshA.push()
        #expect(pushResult.pushed == 1, "push after restart must succeed with no fault")

        // B pulls and receives the row.
        _ = try await fixture.engineB.pull()

        let onB = try await fixture.queryB(id: rowID)
        #expect(onB != nil, "B must receive the row after A recovers from heartbeat crash")
        #expect(onB?["title"] == .text("heartbeat-crash"))
    }

    // MARK: - (5) FaultInjector partial batch failure

    /// Push a batch of 3 rows with a partialBatchFailure(count:1) fault.
    /// Record 0 fails at per-record level (retry_count++, stays in outbox).
    /// Records 1 and 2 succeed (confirmed, removed from outbox).
    ///
    /// After the partial failure:
    ///   - Outbox has 1 entry remaining.
    ///   - B pulling at this point sees only the 2 confirmed rows.
    ///
    /// Second push (no fault): the remaining entry is retried and confirmed.
    /// B pulls again and receives all 3 rows. Estates converge.
    ///
    /// Parked-across-restart sub-check: after convergence, park an entry directly,
    /// restart, and verify the parked entry is still excluded from the next push batch.
    @Test("(5) partial batch failure — retry counts increment, retried on next push, estates converge")
    func partialBatchFailureRetryAndConverge() async throws {
        let fixture = try await TwoEstateFixture.make()
        await fixture.detachAutomaticPush()
        let ids = (0..<3).map { _ in UUID() }

        // Write 3 rows on A.
        for (i, id) in ids.enumerated() {
            try await fixture.writeA(row: [
                "id": .uuid(id),
                "title": .text("partial-\(i)"),
                "value": .int(Int64(i))
            ])
        }
        // Wait for observer to append all 3 outbox entries.
        _ = try await waitUntil { try await OutboxStore.readBatch(from: fixture.storageA).count == 3 }
        let batchBefore = try await OutboxStore.readBatch(from: fixture.storageA)
        #expect(batchBefore.count == 3, "must have 3 outbox entries before partial push")

        // Inject partial batch failure: first record fails, records 1 and 2 succeed.
        let injector = FaultInjector()
        await injector.enqueue(.partialBatchFailure(count: 1), for: .modifyRecords)
        await fixture.cloud.setFaults(injector)

        // First push — partial failure applied.
        let partialResult = try await fixture.engineA.push()

        // 2 records succeeded (confirmed), 1 failed (retained in outbox).
        #expect(partialResult.pushed == 2, "partial push must confirm 2 records")

        // Outbox must have 1 entry remaining.
        let outboxAfterPartial = try await OutboxStore.readBatch(from: fixture.storageA)
        #expect(outboxAfterPartial.count == 1, "exactly 1 outbox entry must remain after partial failure")

        // That entry must have retry_count == 1.
        let survivingEntry = outboxAfterPartial[0]
        #expect(survivingEntry.retryCount == 1,
                "failed entry must have retry_count incremented to 1; got \(survivingEntry.retryCount)")

        // B pulls: receives only the 2 confirmed rows.
        _ = try await fixture.engineB.pull()
        let metaB_partial = try await fixture.syncMetaB(table: "items")
        #expect(metaB_partial.count == 2,
                "B must have 2 sync-meta entries after partial push (1 row not yet confirmed)")

        // Remove fault injector for the retry push.
        await fixture.cloud.setFaults(nil)

        // Second push (no fault): retries the remaining entry.
        let retryResult = try await fixture.engineA.push()
        #expect(retryResult.pushed == 1, "retry push must confirm the remaining entry")

        // Outbox is now empty.
        let outboxFinal = try await OutboxStore.readBatch(from: fixture.storageA)
        #expect(outboxFinal.count == 0, "outbox must be empty after retry push")

        // B pulls again: receives the 3rd row. Both estates converge.
        _ = try await fixture.engineB.pull()

        let metaB_final = try await fixture.syncMetaB(table: "items")
        #expect(metaB_final.count == 3,
                "B must have all 3 sync-meta entries after retry push and second pull")

        for id in ids {
            let onB = try await fixture.queryB(id: id)
            #expect(onB != nil, "row \(id) must be present on B after full convergence")
        }

        // Sub-check: parked entries stay parked across restart.
        // Write a fresh entry, park it, restart, and verify it remains parked.
        let parkTestID = UUID()
        try await fixture.writeA(row: [
            "id": .uuid(parkTestID), "title": .text("park-test"), "value": .int(0)
        ])
        _ = try await waitUntil { try await OutboxStore.readBatch(from: fixture.storageA).count > 0 }
        let parkBatch = try await OutboxStore.readBatch(from: fixture.storageA)
        #expect(parkBatch.count == 1, "must have 1 fresh entry for park test")
        let entryToPark = parkBatch[0]
        try await OutboxStore.park(id: entryToPark.id, from: fixture.storageA)

        // Verify the parked entry is excluded from readBatch.
        let afterPark = try await OutboxStore.readBatch(from: fixture.storageA)
        #expect(afterPark.count == 0, "parked entry must not appear in readBatch")
        let parkedList = try await OutboxStore.parkedEntries(from: fixture.storageA)
        #expect(parkedList.count == 1, "parkedEntries must show the parked entry")

        // Restart A: parked entry must remain parked after disable/enable.
        let freshA = try await fixture.restartEngine(fixture.engineA, storage: fixture.storageA)

        let afterRestart_active = try await OutboxStore.readBatch(from: fixture.storageA)
        let afterRestart_parked = try await OutboxStore.parkedEntries(from: fixture.storageA)
        #expect(afterRestart_active.count == 0, "parked entry must not appear in readBatch after restart")
        #expect(afterRestart_parked.count == 1, "parked entry must persist across restart")

        // Push with fresh engine: must push 0 records (parked entry is excluded).
        let parkPush = try await freshA.push()
        #expect(parkPush.pushed == 0, "parked entry must not be pushed even after restart")
    }
}
