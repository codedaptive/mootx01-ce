// SharedResidentRecoveryTests+Notifications.swift
//
// Commit notifications around recovery and publication (S-280): a late foreign
// commit is applied after the snapshot install, and nonbinary caller staging
// never publishes. A notification queued during a delete: +DeleteNotification.
//
// Roots (each with a Rust twin of the same snake_case name):
//   lateNotificationSurvivesRecoveryInstall
//   callerStagingNonbinaryReplacementDoesNotPublish
//
// Shared fixtures (the rig, `RecoveryStorage`, `ScriptedObserver`, install
// receipts): SynapseKitTestSupport+*.swift. The suite and its traits:
// SharedResidentRecoveryTests.swift.

import Testing
import EngramLib
import Foundation
import PersistenceKit
import PersistenceKitSQLite
@testable import SynapseKit

extension SharedResidentRecoveryTests {

    /// S-280. A foreign commit lands after the recovery snapshot. Its notification
    /// arrives during the recovery and is applied after the install. Two duplicates
    /// of earlier commits arrive with it: one of a row the snapshot holds, and one
    /// of a row a later commit deletes. The late delete must survive the install,
    /// so the older snapshot does not resurrect the deleted row. Success installs
    /// the snapshot before it returns.
    @Test(arguments: [true, false])
    func lateNotificationSurvivesRecoveryInstall(sidecar: Bool) async throws {
        let rig = try await Rig.make(sidecar: sidecar)
        let base = try await publishBase(rig)
        let windowed = try await oweWindow(rig, scenario: sidecar ? .sidecarSmall : .memorySmall, base: base)
        let history = await rig.storage.scripted.changes(untilItem: "win-5")
        let duplicateHeld = try #require(history.last(where: { $0.itemID == "kept-1" }))
        let duplicateDeleted = try #require(history.last(where: { $0.itemID == lateDeletedItem }))
        var lateValues = try #require(duplicateHeld.values)
        let lateRowID = UUID()
        lateValues["id"] = .uuid(lateRowID)
        lateValues["item_id"] = .text(lateItem)
        lateValues["payload"] = payload(seed: lateSeed)
        let lateRow = lateValues
        let storage = rig.storage
        let fired = Latch()

        storage.armAfterNextTransaction {
            storage.scripted.hold()
            storage.scripted.redeliver(duplicateHeld)
            storage.scripted.redeliver(duplicateDeleted)
            _ = try await storage.rowStore.delete(
                table: "vectors", where: .eq(Column(table: "vectors", name: "item_id"), .text(lateDeletedItem)))
            _ = try await storage.rowStore.upsert(table: "vectors", values: lateRow, conflictColumns: uniqueColumns)
            _ = await storage.scripted.changes(untilItem: lateItem)
            storage.scripted.release()
            fired.raise()
        }

        try await rig.store.publishResidentIndex()
        #expect(fired.isRaised, "the foreign commit must land inside the publish")
        #expect(storage.scripted.subscriberCount > 0, "recovery must subscribe to PersistenceKit's commit notifications")
        #expect(
            storage.scripted.replayedDeliveries == 2 * storage.scripted.subscriberCount,
            "both duplicates must reach the store's subscription")
        let atReturn = Set(try await served(rig.store).map(\.itemID))
        let untouched = Set(windowed.keys).subtracting([lateDeletedItem])
        #expect(atReturn.isSuperset(of: untouched), "success must install the snapshot before it returns")

        var expected = windowed
        expected.removeValue(forKey: lateDeletedItem)
        expected[lateItem] = lateSeed
        await rig.installed.wait(for: lateRowID)
        try await expectServes(rig.store, expected)
        let durable = try await rig.committedRows()
        #expect(durable[lateItem] != nil, "the late commit must be durable")
        #expect(durable[lateDeletedItem] == nil, "the late delete must be durable")
    }

    /// Caller staging of a nonbinary row over a pending binary position does not
    /// publish the window. Staging returns without writing the sidecar or changing
    /// the resident snapshot, and the rollback leaves both as they were. A later
    /// committed nonbinary replacement reaches the resident state only through its
    /// own commit notification.
    @Test(arguments: NonbinaryCase.allCases)
    func callerStagingNonbinaryReplacementDoesNotPublish(scenario: NonbinaryCase) async throws {
        let rig = try await Rig.make(sidecar: scenario.sidecar)
        let store = rig.store
        let base = try await publishBase(rig)
        let window = windowBatch(2)
        try await store.beginDeferredIndex()
        try await store.addPayloads(inputs(window))

        let pending = "win-0"
        let keysBefore = await store.snapshotForTesting().keys
        let writesBefore = await store.sidecarWriteCount
        let stagingFailure = Slot<any Error>()
        var rolledBack = false
        do {
            try await rig.storage.transaction(isolation: .serializable) { (txn: any StorageTransaction) async throws -> Void in
                do {
                    try await store.addPayloads([nonbinary(pending, scenario)], into: txn.rowStore)
                } catch {
                    stagingFailure.put(error)
                }
                #expect(await store.snapshotForTesting().keys == keysBefore, "staging must not change the resident snapshot")
                #expect(await store.sidecarWriteCount == writesBefore, "staging must not write the sidecar")
                throw RecoveryRollback()
            }
        } catch is RecoveryRollback {
            rolledBack = true
        }
        #expect(rolledBack, "the staging transaction must roll back")
        try #require(stagingFailure.get() == nil, "caller nonbinary staging must succeed without publishing")
        #expect(await store.snapshotForTesting().keys == keysBefore, "the rollback must leave the resident snapshot unchanged")

        let marker = RecoveryRow(item: "after-rollback", seed: 7_000)
        try await rig.storage.transaction(isolation: .serializable) { (txn: any StorageTransaction) async throws -> Void in
            try await store.addPayloads(inputs([marker]), into: txn.rowStore)
        }
        // The committed marker bounds earlier stream deliveries; rollback emits no notification.
        let notified = await rig.storage.scripted.changes(untilItem: marker.item)
        let nonbinaryKind = TypedValue.int(Int64(scenario.payload.kind.rawValue))
        #expect(
            !notified.contains(where: { $0.itemID == pending && $0.values?["kind"] == nonbinaryKind }),
            "PersistenceKit must not notify the rolled-back nonbinary row")

        try await store.publishResidentIndex()
        let expected = base.merging(seeds(window + [marker])) { _, new in new }
        try await expectServes(store, expected)
        let durable = try await rig.committedRows()
        let binaryKind = TypedValue.int(Int64(VectorKind.binary.rawValue))
        #expect(durable[pending]?["kind"] == binaryKind, "the rolled-back nonbinary must not be committed")

        let replaced = "win-1"
        let keysBeforeCommit = await store.snapshotForTesting().keys
        try await rig.storage.transaction(isolation: .serializable) { (txn: any StorageTransaction) async throws -> Void in
            try await store.addPayloads([nonbinary(replaced, scenario)], into: txn.rowStore)
            #expect(await store.snapshotForTesting().keys == keysBeforeCommit, "a committed nonbinary must not mirror before its commit")
        }
        let committed = await rig.storage.scripted.changes(untilItem: replaced)
        await rig.installed.wait(for: try #require(committed.last?.rowKey))
        try await expectServes(store, expected.filter { $0.key != replaced })
        let durableAfter = try await rig.committedRows()
        #expect(durableAfter[replaced]?["kind"] == nonbinaryKind, "the committed nonbinary must be durable")
    }

    @Test(.timeLimit(.minutes(1)))
    func cleanStorePublishStartsTheCommitObserver() async throws {
        let storage = try await openInMemoryVectorStorage()
        try await insertRawVectorRow(into: storage.rowStore, cells: ["item_id": .text("good")])
        let store = VectorStore(storage: storage)
        let probe = Engram(blocks: 0, 0, 0, 0)
        #expect(try await store.findNearest(probe: probe, modelID: "m", limit: 10).map(\.itemID) == ["good"])

        try await store.publishResidentIndex()

        let receipts = InstallReceipts()
        await store._setResidentNotificationInstallProbe { receipts.accept($0) }
        let lateID = UUID()
        try await insertRawVectorRow(
            into: storage.rowStore, cells: ["id": .uuid(lateID), "item_id": .text("late")])
        await receipts.wait(for: lateID)

        let matches = try await store.findNearest(probe: probe, modelID: "m", limit: 10)
        #expect(matches.map(\.itemID).sorted() == ["good", "late"])
    }

    @Test(.timeLimit(.minutes(1)))
    func commitBetweenFirstReadAndPublishReachesResidentState() async throws {
        let storage = try await openInMemoryVectorStorage()
        try await insertRawVectorRow(into: storage.rowStore, cells: ["item_id": .text("good")])
        let store = VectorStore(storage: storage)
        let receipts = InstallReceipts()
        await store._setResidentNotificationInstallProbe { receipts.accept($0) }
        let probe = Engram(blocks: 0, 0, 0, 0)
        #expect(try await store.findNearest(probe: probe, modelID: "m", limit: 10).map(\.itemID) == ["good"])

        let lateID = UUID()
        try await insertRawVectorRow(
            into: storage.rowStore, cells: ["id": .uuid(lateID), "item_id": .text("late")])
        try await store.publishResidentIndex()
        await receipts.wait(for: lateID)

        let matches = try await store.findNearest(probe: probe, modelID: "m", limit: 10)
        #expect(matches.map(\.itemID).sorted() == ["good", "late"])
    }
}
