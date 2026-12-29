// CloudKitOlderThanPurgeAtomicityTests.swift
//
// R-310: on CloudKit, the purge of a row's outbox entries older than a winning
// inbound upsert or tombstone runs inside the apply's transaction, and its error
// propagates. A failed purge rolls the apply back and fails the pull, so the
// record is offered again on the next pull. Skew replay at enable keeps a held
// record queued when its purge fails, whatever the error case.
//
// The fault is scripted on the `_ck_outbox` side table only. It hits the
// two-clause query the older-than purge makes and its by-id delete. Parked
// cleanup meets no parked entry in these flows, and the coalescing append runs
// only at a local write, so the older-than purge is the statement that fails.
//
// The pull and enable tests are in CloudKitOlderThanPurgeAtomicityTests+PullAndEnable.swift
// and the suite's helpers in CloudKitOlderThanPurgeAtomicityTests+Helpers.swift. The fault
// script is OlderThanPurgeMode.swift, OlderThanPurgeFault.swift, OlderThanPurgeFaults.swift and
// OlderThanPurgeFaultStorage.swift; the fixtures are OlderThanPurgeTime.swift,
// OlderThanPurgeArm.swift, OlderThanPurgeRelation.swift, OlderThanPurgeFixture.swift and
// PullBoundaryCounter.swift.

import Foundation
import ConvergenceKit
import Testing
@testable import ConvergenceKitCloudKit

// MARK: - Suite

@Suite("CloudKit older-than outbox purge runs inside the apply transaction (R-310)")
struct CloudKitOlderThanPurgeAtomicityTests {

    // MARK: - Store: the purge's own errors and its count

    @Test("the older-than purge throws the query or delete error it meets, and removes nothing",
          arguments: OlderThanPurgeMode.allCases)
    func storePurgeThrowsTheFaultAndRemovesNothing(mode: OlderThanPurgeMode) async throws {
        let storage = try await makeStorage()
        let rowKey = UUID()
        try await seedOutboxEntry(storage, rowKey: rowKey, time: OlderThanPurgeTime.outbox)

        await storage.faults.arm(mode)
        do {
            _ = try await OutboxStore.deleteMatchingOlderThan(
                tableName: "items", rowKey: rowKey.uuidString,
                hlc: OlderThanPurgeTime.hlc(OlderThanPurgeTime.remote), from: storage)
            Issue.record("the older-than purge must throw when \(mode) is armed")
        } catch {
            #expect(matchesFault(error, mode), "the purge must propagate the fault itself, not swallow it")
        }
        await storage.faults.disarm()

        #expect(try await outboxCount(storage, rowKey: rowKey) == 1,
                "a purge that throws must leave the older entry queued")
    }

    @Test("the older-than purge removes only the target row's entries strictly older than the write, and counts them",
          arguments: OlderThanPurgeRelation.allCases)
    func storePurgeRemovesStrictlyOlderEntriesOnly(relation: OlderThanPurgeRelation) async throws {
        let storage = try await makeStorage()
        let target = UUID()
        let bystander = UUID()
        if let time = relation.entryTime {
            try await seedOutboxEntry(storage, rowKey: target, time: time)
        }
        try await seedOutboxEntry(storage, rowKey: bystander, time: OlderThanPurgeTime.outbox)
        try await seedOutboxEntry(storage, table: "other_items", rowKey: target, time: OlderThanPurgeTime.outbox)

        let removed = try await OutboxStore.deleteMatchingOlderThan(
            tableName: "items", rowKey: target.uuidString,
            hlc: OlderThanPurgeTime.hlc(OlderThanPurgeTime.remote), from: storage)

        #expect(removed == relation.expectedRemoved, "the count must be the entries actually removed")
        #expect(try await outboxCount(storage, rowKey: target) == relation.expectedRemaining,
                "an equal or newer entry for the row must stay queued, and a zero-row purge removes nothing")
        #expect(try await outboxCount(storage, rowKey: bystander) == 1, "another row's entry must stay queued")
        #expect(try await outboxCount(storage, table: "other_items", rowKey: target) == 1,
                "the same row key in another table must stay queued")
    }

    @Test("the older-than purge counts every candidate it removes, and keeps other rows and tables")
    func storePurgeCountsEveryRemovedCandidate() async throws {
        let storage = try await makeStorage()
        let target = UUID()
        let bystander = UUID()
        // Two candidates for one row: the coalescing append never writes both, so they are seeded directly.
        try await seedRawOutboxRow(storage, rowKey: target, time: OlderThanPurgeTime.outbox)
        try await seedRawOutboxRow(storage, rowKey: target, time: OlderThanPurgeTime.outbox)
        try await seedRawOutboxRow(storage, rowKey: bystander, time: OlderThanPurgeTime.outbox)
        try await seedOutboxEntry(storage, table: "other_items", rowKey: target, time: OlderThanPurgeTime.outbox)

        let removed = try await OutboxStore.deleteMatchingOlderThan(
            tableName: "items", rowKey: target.uuidString,
            hlc: OlderThanPurgeTime.hlc(OlderThanPurgeTime.remote), from: storage)

        #expect(removed == 2, "both older candidates must be counted")
        #expect(try await outboxCount(storage, rowKey: target) == 0)
        #expect(try await outboxCount(storage, rowKey: bystander) == 1)
        #expect(try await outboxCount(storage, table: "other_items", rowKey: target) == 1)
    }

    // MARK: - Apply: rollback and retry across the five arms

    @Test("a failed older-than purge rolls the apply back, and the same record applies once the fault is gone",
          arguments: OlderThanPurgeArm.allCases, OlderThanPurgeMode.allCases)
    func applyRollsBackWhenOlderThanPurgeFails(arm: OlderThanPurgeArm, mode: OlderThanPurgeMode) async throws {
        let storage = try await makeStorage()
        let applier = CloudKitStateActor(containerIdentifier: nil)
        let table = SyncedTable(name: "items", primaryKeyColumn: "id", conflictPolicy: arm.policy)
        let rowKey = UUID()
        let bystander = UUID()

        // A local row at the seed time, and two pending local writes older than the remote write.
        try await applier.applyInbound(
            OlderThanPurgeFixture.decodedUpsert(rowKey, note: "local", time: OlderThanPurgeTime.seed,
                                                stamped: arm.policy == .fieldLevelLWW),
            syncedTable: table, storage: storage)
        try await seedOutboxEntry(storage, rowKey: rowKey, time: OlderThanPurgeTime.outbox)
        try await seedOutboxEntry(storage, rowKey: bystander, time: OlderThanPurgeTime.outbox)
        let before = try await snapshot(storage)

        await storage.faults.arm(mode)
        do {
            try await applier.applyInbound(
                OlderThanPurgeFixture.remoteRecord(rowKey, arm: arm), syncedTable: table, storage: storage)
            Issue.record("\(arm) must throw when its older-than purge fails with \(mode)")
        } catch {
            #expect(isPurgeFailure(error, mode), "the purge's failure must reach the caller")
        }
        await storage.faults.disarm()

        #expect(try await snapshot(storage) == before,
                "a failed purge must roll back the value, the HLC bookkeeping and the queued entries together")

        try await applier.applyInbound(
            OlderThanPurgeFixture.remoteRecord(rowKey, arm: arm), syncedTable: table, storage: storage)
        #expect(try await note(storage, rowKey) == arm.remoteNote, "the retried record must apply")
        #expect(try await outboxCount(storage, rowKey: rowKey) == 0, "the retried apply must purge the older entry")
        #expect(try await outboxCount(storage, rowKey: bystander) == 1,
                "the purge is scoped to the applied row")
    }

    @Test("a purge whose first candidate delete succeeds and second fails rolls back both entries and the apply",
          arguments: OlderThanPurgeArm.allCases, [OlderThanPurgeMode.deleteError, .deleteConstraint])
    func applyRollsBackAfterAPriorCandidateDelete(arm: OlderThanPurgeArm, mode: OlderThanPurgeMode) async throws {
        let storage = try await makeStorage()
        let applier = CloudKitStateActor(containerIdentifier: nil)
        let table = SyncedTable(name: "items", primaryKeyColumn: "id", conflictPolicy: arm.policy)
        let rowKey = UUID()

        try await applier.applyInbound(
            OlderThanPurgeFixture.decodedUpsert(rowKey, note: "local", time: OlderThanPurgeTime.seed,
                                                stamped: arm.policy == .fieldLevelLWW),
            syncedTable: table, storage: storage)
        // Two candidates for the row, seeded directly: the first delete will succeed, the second will fail.
        try await seedRawOutboxRow(storage, rowKey: rowKey, time: OlderThanPurgeTime.outbox)
        try await seedRawOutboxRow(storage, rowKey: rowKey, time: OlderThanPurgeTime.outbox)
        let before = try await snapshot(storage)

        await storage.faults.arm(mode, passingDeletes: 1)
        do {
            try await applier.applyInbound(
                OlderThanPurgeFixture.remoteRecord(rowKey, arm: arm), syncedTable: table, storage: storage)
            Issue.record("\(arm) must throw when the second candidate's delete fails with \(mode)")
        } catch {
            #expect(isPurgeFailure(error, mode), "the second delete's failure must reach the caller")
        }
        await storage.faults.disarm()

        #expect(try await snapshot(storage) == before,
                "the first candidate's delete must roll back with the apply: both entries, the row and the HLC metadata")
        #expect(try await outboxCount(storage, rowKey: rowKey) == 2)

        try await applier.applyInbound(
            OlderThanPurgeFixture.remoteRecord(rowKey, arm: arm), syncedTable: table, storage: storage)
        #expect(try await note(storage, rowKey) == arm.remoteNote)
        #expect(try await outboxCount(storage, rowKey: rowKey) == 0, "the retry must remove both candidates")
    }
}
