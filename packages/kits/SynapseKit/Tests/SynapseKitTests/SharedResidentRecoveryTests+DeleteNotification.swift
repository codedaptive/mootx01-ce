// SharedResidentRecoveryTests+DeleteNotification.swift
//
// Commit notifications (S-280): a notification queued while a delete holds the
// publication turn installs with no further publish.
//
// Root (with a Rust twin of the same snake_case name):
//   notificationDuringDeleteInstallsWithoutAnotherPublish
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
    /// A foreign commit arrives while a delete holds the publication turn. The
    /// delete's own notification and the foreign one are both queued during the
    /// turn, so its release must schedule their install. The installed snapshot
    /// then holds the foreign row with no further publish, write or search. Setup
    /// subscribes the store through a benign caller-transaction rewrite of an
    /// existing row, and the store settles before the delete begins.
    @Test func notificationDuringDeleteInstallsWithoutAnotherPublish() async throws {
        let rig = try await Rig.make(sidecar: false)
        let store = rig.store
        let storage = rig.storage
        _ = try await publishBase(rig)
        var foreignValues = try #require(try await rig.committedRows()["kept-1"])
        let foreignRowID = UUID()
        foreignValues["id"] = .uuid(foreignRowID)
        foreignValues["item_id"] = .text(lateItem)
        foreignValues["payload"] = payload(seed: lateSeed)
        let foreign = foreignValues
        // The base commits reach the store's stream before the delete's notification is held.
        _ = await storage.scripted.changes(untilItem: "kept-3")

        // A caller-transaction write subscribes the store. Rewriting kept-0 with its
        // own payload changes nothing, yet PersistenceKit still announces the update.
        try await storage.transaction(isolation: .serializable) { (txn: any StorageTransaction) async throws -> Void in
            try await store.addPayloads(inputs([baseRows[0]]), into: txn.rowStore)
        }
        try #require(storage.scripted.subscriberCount > 0, "a caller-transaction write must subscribe the store to commit notifications")
        let touched = await storage.scripted.changes(untilItem: "kept-0")
        await rig.installed.wait(for: try #require(touched.last?.rowKey))
        try await store.publishResidentIndex()
        let settled = await store._residentNotificationWorkForTesting()
        try #require(
            settled.queued == 0 && !settled.scheduled,
            "setup must leave no queued notification or worker: queued \(settled.queued), scheduled \(settled.scheduled)")

        // The delete's notification is held. The hook commits the foreign row, then
        // releases both, so each reaches the store inside the delete's turn.
        storage.scripted.hold()
        await store._armWriteMirrorInterleave(at: .binaryApply) { _ in
            _ = try await storage.rowStore.upsert(table: "vectors", values: foreign, conflictColumns: uniqueColumns)
            storage.scripted.release()
            await storage.scripted.handled(item: lateItem)
        }
        try await store.deleteVectors(keys: [VectorExactKey(itemID: lateDeletedItem, vectorIndex: 0, modelID: "minilm")])

        let work = await store._residentNotificationWorkForTesting()
        try #require(
            work.queued == 0 || work.scheduled,
            "a notification queued during the delete must have a worker: queued \(work.queued), scheduled \(work.scheduled)")
        await rig.installed.wait(for: foreignRowID)

        let snapshot = await store.snapshotForTesting()
        let live = snapshot.keys.indices.filter { !snapshot.isTombstoned($0) }
        let liveItems = live.map { snapshot.keys[$0].itemID }
        #expect(Set(liveItems) == ["kept-0", "kept-1", "kept-3", lateItem], "the install holds the committed rows only; got \(liveItems)")
        #expect(liveItems.count == Set(liveItems).count, "no row may be installed twice")
        let slot = try #require(live.first(where: { snapshot.keys[$0].itemID == lateItem }))
        #expect(
            snapshot.vectorBytes(at: slot) == VectorPayload(engram: engram(seed: lateSeed)).bytes,
            "the install must hold the foreign payload")
    }
}
