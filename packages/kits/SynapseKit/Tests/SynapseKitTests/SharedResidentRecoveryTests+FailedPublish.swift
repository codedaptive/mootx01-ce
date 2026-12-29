// SharedResidentRecoveryTests+FailedPublish.swift
//
// A failed or rolled-back publication, then recovery: the retry serves exactly
// the committed rows, and rolled-back caller staging is never served. A write
// racing recovery is in the integration group:
// Tests/Integration/SynapseKitIntegrationTests/SharedResidentRecoveryIntegrationTests.swift.
//
// Roots (each with a Rust twin of the same snake_case name):
//   failedPublishRetryServesCommittedRows
//   rolledBackStagingIsAbsentAfterPublish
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

    /// Failed window, then a retry, with a shadow build on the same model. The
    /// retry serves exactly the committed serving rows. Recovery leaves every
    /// `vectors` row (serving, shadow, replaced or deleted) and the shadow registry
    /// as they were, and the handle is still the shared one.
    // Keep the 257-position large window above the 256-record incrementalPublishLimit;
    // the injected failure occurs at flush, before branch selection.
    // slow: asserted recovery cases include the 257-position window past the 256 publish limit; ~2.5 s alone for all four cases (serial runs, 2026-11-05, debug build).
    @Test(arguments: WindowShape.allCases)
    func failedPublishRetryServesCommittedRows(shape: WindowShape) async throws {
        let rig = try await Rig.make(sidecar: true)
        let base = try await publishBase(rig)
        var expected = try await failWindow(rig, rows: shape.rows, base: base)
        if shape.deletesBaseRow {
            try await rig.store.deleteVectors(keys: [VectorExactKey(itemID: "kept-2", vectorIndex: 0, modelID: "minilm")])
            expected.removeValue(forKey: "kept-2")
        }
        try await rig.store.beginShadowGeneration(modelIDs: ["minilm"])
        try await rig.store.addPayloads(inputs(shadowRows))

        let vectorsBefore = try await rig.tableRows("vectors", keyedBy: "id")
        let registryBefore = try await rig.tableRows("vector_generations", keyedBy: "model_id")
        try await rig.store.publishResidentIndex()
        let vectorsAfter = try await rig.tableRows("vectors", keyedBy: "id")
        let registryAfter = try await rig.tableRows("vector_generations", keyedBy: "model_id")

        #expect(vectorsAfter == vectorsBefore, "recovery must not write durable vector or shadow rows")
        #expect(registryAfter == registryBefore, "recovery must not write the shadow registry")
        try await expectServes(rig.store, expected)
        let again = try VectorStore.shared(for: rig.storage, sidecarURL: rig.sidecarURL)
        #expect(again === rig.store, "the retry must run on the same shared handle")
    }

    /// Caller staging that rolls back is never served after the next publish, and
    /// its replacement of a committed row never replaces the committed payload.
    /// Committed caller staging is served. PersistenceKit notifies only the commit.
    @Test(arguments: StagingCase.allCases)
    func rolledBackStagingIsAbsentAfterPublish(scenario: StagingCase) async throws {
        let rig = try await Rig.make(sidecar: scenario.sidecar)
        let store = rig.store
        let committed = (0..<3).map { RecoveryRow(item: "kept-\($0)", seed: 1 + $0) }
        let transactional = (0..<3).map { RecoveryRow(item: "txn-\($0)", seed: 7_000 + $0) }
        let newStaged = (0..<scenario.stagedRows).map { RecoveryRow(item: "staged-\($0)", seed: 20_000 + $0) }
        let replacement = RecoveryRow(item: committed[0].item, seed: 30_000)
        let staged = newStaged + [replacement]

        try await store.beginDeferredIndex()
        try await store.addPayloads(inputs(committed))

        var rolledBack = false
        do {
            try await rig.storage.transaction(isolation: .serializable) { (txn: any StorageTransaction) async throws -> Void in
                try await store.addPayloads(inputs(staged), into: txn.rowStore)
                throw RecoveryRollback()
            }
        } catch is RecoveryRollback {
            rolledBack = true
        }
        #expect(rolledBack, "the staging transaction must roll back")

        try await rig.storage.transaction(isolation: .serializable) { (txn: any StorageTransaction) async throws -> Void in
            try await store.addPayloads(inputs(transactional), into: txn.rowStore)
        }
        // The final committed row is an ordered-stream marker; rollback emits no notification.
        let notified = await rig.storage.scripted.changes(untilItem: "txn-2")
        try await store.publishResidentIndex()

        let expected = seeds(committed + transactional)
        let stagedIDs = Set(newStaged.map(\.item))
        let rolledBackPayloads = Set(staged.map { payload(seed: $0.seed) })
        let notifiedIDs = Set(notified.compactMap(\.itemID))
        let notifiedPayloads = Set(notified.compactMap { $0.values?["payload"] })
        #expect(notifiedIDs.isSuperset(of: Set(expected.keys)), "PersistenceKit must notify every committed row")
        #expect(notifiedIDs.isDisjoint(with: stagedIDs), "PersistenceKit must not notify a rolled-back row")
        #expect(notifiedPayloads.isDisjoint(with: rolledBackPayloads), "PersistenceKit must not notify a rolled-back payload")

        let durable = try await rig.committedRows()
        #expect(Set(durable.keys).isDisjoint(with: stagedIDs), "a rolled-back row must not be committed")
        #expect(durable[replacement.item]?["payload"] == payload(seed: committed[0].seed), "a rolled-back replacement must not be committed")

        await rig.installed.wait(for: try #require(notified.last?.rowKey))
        try await expectServes(store, expected)
    }
}
