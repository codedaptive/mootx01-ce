// SharedResidentRecoveryTests+ServingLanes.swift
//
// The serving float lane and the shadow peak through shadow commits and recovery
// (B-16a). Retired-generation deletes: +RetiredGeneration.
//
// Roots (each with a Rust twin of the same snake_case name):
//   shadowTransactionKeepsServingGraphResident
//   recoveryPreservesCumulativeShadowPeak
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

    /// SPEC B-16a (R-251). A caller-transaction shadow commit preserves serving
    /// float-index and HNSW residency, live count, build count and membership epoch
    /// through notification handling and the following publish. Queries exclude
    /// shadow-only rows and retain the serving vector at a replaced position;
    /// committed serving rows are unchanged and only staged rows enter the table.
    /// With `deferredWindow`, the shadow commit lands inside a deferred-index window
    /// that the publish after it closes, and the serving state must still hold.
    @Test(arguments: [true, false])
    func shadowTransactionKeepsServingGraphResident(deferredWindow: Bool) async throws {
        let rig = try await Rig.make(sidecar: false)
        let store = rig.store
        let storage = rig.storage
        // The store subscribes in the first transaction, so every later commit reaches it.
        let serving = servingFloatRows
        try await storage.transaction(isolation: .serializable) { (txn: any StorageTransaction) async throws -> Void in
            try await store.addPayloads(floatInputs(serving), into: txn.rowStore)
        }
        let setup = try #require(try await rig.committedRows()["f-2"])
        await rig.installed.wait(for: try #require(committedKey(of: setup)))

        _ = try await store.findNearestFloat(probe: [0, 1, 0, 0], modelID: floatModelID, limit: 3)
        try await store.rebuildHNSWIndex(for: floatModelID)
        let lane = await floatLane(store)
        let stamp = await store._hnswMembershipStamp(for: floatModelID)
        #expect(lane.floatResident && lane.graphResident, "setup: the serving float index and graph must both be resident")
        #expect(lane.liveCount == UInt32(serving.count), "setup: the live count must cover the serving rows")

        _ = try await store.beginShadowGeneration(modelIDs: [floatModelID])
        if deferredWindow { try await store.beginDeferredIndex() }
        let tableBefore = try await rig.tableRows("vectors", keyedBy: "id")
        let registryBefore = try await rig.tableRows("vector_generations", keyedBy: "model_id")
        let staged = shadowFloatRows
        try await storage.transaction(isolation: .serializable) { (txn: any StorageTransaction) async throws -> Void in
            try await store.addPayloads(floatInputs(staged), into: txn.rowStore)
        }
        // The last staged row is handled after every earlier notification of the commit.
        await storage.scripted.handled(item: shadowNewItem)
        try await store.publishResidentIndex()

        #expect(await floatLane(store) == lane, "the shadow commit and the publish after it must leave the serving float lane as it was")
        #expect(await store._hnswMembershipStamp(for: floatModelID) == stamp, "a shadow commit must not move the membership epoch")
        let tableAfter = try await rig.tableRows("vectors", keyedBy: "id")
        #expect(tableBefore.allSatisfy { tableAfter[$0.key] == $0.value }, "the commit must not change any committed row")
        #expect(tableAfter.count == tableBefore.count + staged.count, "only the staged rows are added")
        let registryAfter = try await rig.tableRows("vector_generations", keyedBy: "model_id")
        #expect(registryAfter == registryBefore, "the serving generation must not move")

        let shadowHits = try await store.findNearestFloat(probe: [0, 0, 0, 1], modelID: floatModelID, limit: 10)
        #expect(!shadowHits.contains { $0.itemID == shadowNewItem }, "a shadow row must not be served before publish; got \(shadowHits.map(\.itemID))")
        let own = try await store.findNearestFloat(probe: [0, 1, 0, 0], modelID: floatModelID, limit: 1)
        #expect(own.first?.itemID == "f-1", "the serving row keeps its serving vector; got \(own.map(\.itemID))")
        #expect(await store.hnswBuildCount[floatModelID] ?? 0 == lane.builds, "the queries must be answered by the kept graph, not a rebuilt one")
    }

    /// SPEC B-16a peak contract, cumulative per build. A direct shadow write counts
    /// each write, a committed caller-transaction shadow write counts each committed
    /// change (replacements included), and a rolled-back batch counts nothing. Resident
    /// recovery leaves the counter as it is, a shadow publish keeps the build's history,
    /// and the next build starts at zero.
    @Test func recoveryPreservesCumulativeShadowPeak() async throws {
        let rig = try await Rig.make(sidecar: false)
        let store = rig.store
        let storage = rig.storage
        _ = try await publishBase(rig)
        _ = try await store.beginShadowGeneration(modelIDs: ["minilm"])
        #expect(await store.peakShadowStorageBytes(for: "minilm") == 0, "a new build starts at zero")

        // Two direct writes at one position: both revisions count.
        for seed in [50_000, 50_001] {
            try await store.addPayload(
                itemID: "direct", vectorIndex: 0, payload: VectorPayload(engram: engram(seed: seed)),
                modelID: "minilm", modelVersion: "1.0.0", filedAt: recoveryNow)
        }
        var expected = payloadBytes(seed: 50_000) + payloadBytes(seed: 50_001)
        #expect(await store.peakShadowStorageBytes(for: "minilm") == expected, "both direct writes at one position must count")

        var rolledBack = false
        do {
            try await storage.transaction(isolation: .serializable) { (txn: any StorageTransaction) async throws -> Void in
                try await store.addPayloads(inputs([RecoveryRow(item: "rolled", seed: 60_000)]), into: txn.rowStore)
                throw RecoveryRollback()
            }
        } catch is RecoveryRollback {
            rolledBack = true
        }
        #expect(rolledBack, "the staging transaction must roll back")
        #expect(await store.peakShadowStorageBytes(for: "minilm") == expected, "a rolled-back batch must count nothing")

        let committed = [RecoveryRow(item: "c-0", seed: 70_000), RecoveryRow(item: "c-1", seed: 70_001)]
        let replacement = RecoveryRow(item: "c-0", seed: 70_100)
        let fresh = RecoveryRow(item: "c-2", seed: 70_200)
        try await storage.transaction(isolation: .serializable) { (txn: any StorageTransaction) async throws -> Void in
            try await store.addPayloads(inputs(committed), into: txn.rowStore)
        }
        try await storage.transaction(isolation: .serializable) { (txn: any StorageTransaction) async throws -> Void in
            try await store.addPayloads(inputs([replacement, fresh]), into: txn.rowStore)
        }
        // The replacement commits before c-2, so the store's handling of c-2 covers it.
        await storage.scripted.handled(item: fresh.item)
        expected += [70_000, 70_001, 70_100, 70_200].reduce(0) { $0 + payloadBytes(seed: $1) }
        #expect(
            await store.peakShadowStorageBytes(for: "minilm") == expected,
            "each committed shadow change must count, replacements included")

        // Recovery and publish are checked against the counter they start from, so
        // each check fails only for what it proves.
        let counted = await store.peakShadowStorageBytes(for: "minilm")
        try await store.publishResidentIndex()
        #expect(await store.peakShadowStorageBytes(for: "minilm") == counted, "resident recovery must not reduce the counter")
        try await store.publishShadowGeneration(modelIDs: ["minilm"])
        #expect(await store.peakShadowStorageBytes(for: "minilm") == counted, "a shadow publish must keep the build's history")
        _ = try await store.beginShadowGeneration(modelIDs: ["minilm"])
        #expect(await store.peakShadowStorageBytes(for: "minilm") == 0, "a new build must reset the counter")
    }
}
