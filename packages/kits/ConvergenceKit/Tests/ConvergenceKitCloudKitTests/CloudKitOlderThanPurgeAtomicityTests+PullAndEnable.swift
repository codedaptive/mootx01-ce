// CloudKitOlderThanPurgeAtomicityTests: the pull and enable tests (R-310).
//
// Token limit: these tests do not construct a non-nil CKServerChangeToken.
// The in-process fake returns a nil token, so the engine skips TokenStore.save
// even on success. What stays unproven is
// real-token encoding and persistence. The cursor boundary is observed, not
// inferred: `setWillCommitPullCursorObserver` reports it once per successful pull,
// before the cursor assignment, so the ordering is evidence of the callback, not
// of a saved token. The fake's redelivery is boundary-controlled: the record stays
// pending until the boundary acknowledges it, and no token is fabricated.

import Foundation
import CloudKit
import ConvergenceKit
import PersistenceKit
import SubstrateTypes
import Testing
@testable import ConvergenceKitCloudKit
@testable import ConvergenceKitCloudKitTestSupport

extension CloudKitOlderThanPurgeAtomicityTests {

    // MARK: - Pull: a failed purge rolls back its record, and the next pull redelivers

    @Test("a pull whose older-than purge fails fails, applies nothing, and the next pull applies the record",
          arguments: [OlderThanPurgeArm.upsertLWW, .tombstoneLWW], OlderThanPurgeMode.allCases)
    func pullFailsThenNextPullAppliesTheRecord(arm: OlderThanPurgeArm, mode: OlderThanPurgeMode) async throws {
        let storage = try await makeStorage()
        let cloud = CloudZoneFake()
        let rowKey = UUID()
        let record = try OlderThanPurgeFixture.cloudRecord(rowKey, isTombstone: arm.isTombstone)
        await cloud.seed(record: record)
        let engine = try await makeEngine(cloud: cloud, storage: storage, schemaVersion: 1)

        // The cursor boundary: the observer runs once per successful pull, after the apply
        // barrier and before the cursor assignment. Its acknowledgement removes the pending
        // record from the fake, so only a pull that reached the boundary stops the redelivery.
        // Tokens are nil in this fake (see the header), so the observer is the only ordering evidence.
        let boundary = PullBoundaryCounter()
        await engine.stateActor.setWillCommitPullCursorObserver {
            await boundary.hit()
            await cloud.removeRecord(id: CKRecordMapping.recordID(rowKey: rowKey, zone: OlderThanPurgeFixture.zone))
        }

        // A durable token sentinel, written after enable so enable's own token load is untouched.
        // A nil fetched token skips TokenStore.save even on success, so the sentinel can only show
        // that nothing overwrote it, not that a real token was saved.
        let sentinel = Data("durable-token-sentinel".utf8)
        try await TokenStore.saveBlob(sentinel, zoneName: OlderThanPurgeFixture.zoneName, storage: storage)
        let tokenWritesBefore = await storage.faults.tokenWriteCount

        // A row this estate holds, and a pending local write older than the cloud's.
        _ = try await storage.rowStore.upsertSync(
            table: "items", values: ["id": .uuid(rowKey), "note": .text("local")], conflictColumns: ["id"])
        try await seedOutboxEntry(storage, rowKey: rowKey, time: OlderThanPurgeTime.outbox)

        await storage.faults.arm(mode)
        do {
            _ = try await engine.pull()
            Issue.record("a pull must fail when the older-than purge fails with \(mode)")
        } catch {
            #expect(isPurgeFailure(error, mode), "the purge's failure must fail the pull")
        }
        await storage.faults.disarm()

        #expect(await boundary.count == 0, "a failed purge must not reach the cursor boundary")
        #expect(await storage.faults.tokenWriteCount == tokenWritesBefore,
                "a failed pull attempts no token-table write (nil token, so zero by construction)")
        #expect(try await TokenStore.loadBlob(zoneName: OlderThanPurgeFixture.zoneName, storage: storage) == sentinel,
                "the durable token sentinel must be unchanged by the failed pull")
        #expect(try await note(storage, rowKey) == "local", "the failed pull must not keep its apply")
        #expect(try await outboxCount(storage, rowKey: rowKey) == 1, "the failed pull must not purge the older entry")
        if case .enabled(_, _, let lastPullAt) = await engine.state {
            #expect(lastPullAt == nil, "a failed pull must not stamp lastPullAt")
        } else {
            Issue.record("the engine must stay enabled after a failed pull")
        }

        // The same running engine pulls again. The fake still holds the record, so the retry
        // re-fetches it, applies it, and reaches the boundary exactly once.
        let receipt = try await engine.pull()
        #expect(receipt.pulled == 1, "the redelivered record must be counted as applied")
        #expect(await boundary.count == 1, "the retry must reach the cursor boundary exactly once")
        #expect(try await note(storage, rowKey) == arm.remoteNote)
        #expect(try await outboxCount(storage, rowKey: rowKey) == 0)
        #expect(try await TokenStore.loadBlob(zoneName: OlderThanPurgeFixture.zoneName, storage: storage) == sentinel,
                "the successful retry writes no token here: the fetched token is nil, so TokenStore.save is skipped")

        // The following fetch: the boundary acknowledged the record, so none is pending.
        let following = try await engine.pull()
        #expect(following.pulled == 0, "after the boundary is observed, the next fetch carries no pending record")
        #expect(await boundary.count == 2, "a following successful pull reaches the boundary too")
    }

    // MARK: - Skew replay: a refused-looking purge keeps the held record queued

    @Test("a held record whose older-than purge fails at enable stays queued, and a later enable applies it",
          arguments: OlderThanPurgeMode.allCases)
    func skewReplayKeepsHeldRecordWhenPurgeFails(mode: OlderThanPurgeMode) async throws {
        let storage = try await makeStorage()
        let cloud = CloudZoneFake()
        let rowKey = UUID()
        let held = try CKRecordMapping.record(
            from: ["id": .uuid(rowKey), "note": .text("held")],
            table: "items", rowKey: rowKey, hlc: OlderThanPurgeTime.hlc(OlderThanPurgeTime.remote),
            schemaVersion: 2, kitID: OlderThanPurgeFixture.kitID, zone: OlderThanPurgeFixture.zone)
        await cloud.seed(record: held)

        // The v1 engine holds the future-schema record in the skew queue.
        let holder = try await makeEngine(cloud: cloud, storage: storage, schemaVersion: 1)
        _ = try await holder.pull()
        #expect(try await heldCount(storage) == 1)
        try await holder.disable()

        // A pending local write older than the held record. The v2 enable replays it with the purge faulted.
        try await seedOutboxEntry(storage, rowKey: rowKey, time: OlderThanPurgeTime.outbox)
        await storage.faults.arm(mode)
        let replayer = try await makeEngine(cloud: cloud, storage: storage, schemaVersion: 2)
        await storage.faults.disarm()
        #expect(try await heldCount(storage) == 1,
                "a replay whose purge fails must keep the held record queued, whatever the error case")
        #expect(try await note(storage, rowKey) == nil, "the replayed apply must be rolled back")
        #expect(try await outboxCount(storage, rowKey: rowKey) == 1)
        try await replayer.disable()

        // The next enable offers the held record again, and it applies.
        let next = try await makeEngine(cloud: cloud, storage: storage, schemaVersion: 2)
        #expect(try await heldCount(storage) == 0)
        #expect(try await note(storage, rowKey) == "held")
        #expect(try await outboxCount(storage, rowKey: rowKey) == 0)
        try await next.disable()
    }
}
