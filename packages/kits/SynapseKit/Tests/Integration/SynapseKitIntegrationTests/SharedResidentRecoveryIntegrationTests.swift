// SharedResidentRecoveryIntegrationTests.swift
//
// Live recovery of a shared VectorStore handle (SPEC B-3a; R-313) with a write
// racing it: one root, racingWriteSurvivesRecovery. A shared-handle write commits
// after recovery's first snapshot read, and recovery must read again and install
// the racing payload before the writer can touch the resident state.
//
// Integration group (decision 281, global rule 11): the case arms the store's
// real write-mirror seam, starts the racing writer as a real `Task`, and waits on
// PersistenceKit's real change stream for its commit, so it runs the store's
// writer and recovery concurrently over an on-disk SQLite estate, not a unit in
// isolation. The other recovery roots stay in the unit suite
// (Tests/SynapseKitTests/SharedResidentRecoveryTests.swift). Fixtures (the rig,
// `RecoveryStorage`, `ScriptedObserver`, the latches and slots): the
// SynapseKitIntegrationTestSupport+RecoveryFixtures, +Rig, +RecoveryStorage,
// +ScriptedObserver, +ChangeFeed and +RecoveryCells files, and the `Latch` alias in
// SharedResidentRecoveryIntegrationTests+Fixtures.swift. Rust twin (R-14):
// rust/tests/integration/racing_write_recovery_tests.rs.

import Testing
import EngramLib
import Foundation
import PersistenceKit
import PersistenceKitSQLite
@testable import SynapseKit

@Suite("SharedResidentRecovery integration", .serialized, .scratchDirectory)
struct SharedResidentRecoveryIntegrationTests {

    /// Commit a shared-handle write after recovery's first snapshot read, then
    /// hold its mirror until publish returns. Recovery must read again and install
    /// the racing payload before the writer can touch the resident state.
    // Keep the 257-position large window above incrementalPublishLimit (256); a
    // sidecar failure occurs at flush, before branch selection.
    @Test(arguments: StagingCase.allCases)
    func racingWriteSurvivesRecovery(scenario: StagingCase) async throws {
        let rig = try await Rig.make(sidecar: scenario.sidecar)
        let base = try await publishBase(rig)
        var expected = try await oweWindow(rig, scenario: scenario, base: base)
        let store = rig.store
        let fired = Latch()
        let mirrorReached = Latch()
        let releaseMirror = Latch()
        let racer = Slot<Task<Void, Error>>()
        let firstRead = Slot<Int>()
        await store._armWriteMirrorInterleave(at: .committed) { _ in
            mirrorReached.raise()
            await releaseMirror.wait()
        }
        // Also release a suspended writer if publish or a required assertion throws.
        defer { releaseMirror.raise() }
        rig.storage.armAfterNextTransaction {
            firstRead.put(rig.storage.completedTransactions)
            racer.put(Task {
                try await store.addPayload(
                    itemID: racingItem, vectorIndex: 0, payload: VectorPayload(engram: engram(seed: racingSeed)),
                    modelID: "minilm", modelVersion: "1.0.0", filedAt: recoveryNow)
            })
            let notified = await rig.storage.scripted.changes(untilItem: racingItem)
            try #require(notified.last?.itemID == racingItem, "PersistenceKit must deliver the racing commit before recovery resumes")
            // The seam follows the durable write's revision bump. Awaiting the
            // whole write here would wait on recovery's own publication turn.
            await mirrorReached.wait()
            fired.raise()
        }

        try await store.publishResidentIndex()
        try #require(fired.isRaised, "the racing write must commit inside the publish")
        let racing = try #require(racer.get(), "the racing write must be started")
        #expect(
            rig.storage.completedTransactions > (try #require(firstRead.get())),
            "recovery must retry its committed snapshot read after the racing revision bump")
        let snapshot = await store.snapshotForTesting()
        let racingKey = VectorRecordKey(itemID: racingItem, vectorIndex: 0, modelID: "minilm", modelVersion: "1.0.0")
        let slots = snapshot.keys.indices.filter { snapshot.keys[$0] == racingKey && !snapshot.isTombstoned($0) }
        #expect(slots.count == 1, "publish must install the racing row exactly once before its writer mirrors")
        let slot = try #require(slots.first, "the recovery snapshot must contain the racing row before its writer mirrors")
        #expect(snapshot.kind == .binary)
        #expect(
            snapshot.vectorBytes(at: slot) == VectorPayload(engram: engram(seed: racingSeed)).bytes,
            "recovery must install the committed racing payload before its writer mirrors")

        releaseMirror.raise()
        try await racing.value
        expected[racingItem] = racingSeed
        try await expectServes(store, expected)
        let durable = try await rig.committedRows()
        #expect(durable[racingItem] != nil, "the racing write must be committed")
    }
}
