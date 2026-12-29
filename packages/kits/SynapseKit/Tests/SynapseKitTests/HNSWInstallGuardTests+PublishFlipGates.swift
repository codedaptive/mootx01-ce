// HNSWInstallGuardTests+PublishFlipGates.swift
//
// Gates 11 and 13: a publish flip of another model overtakes a swap's rebuild
// attempt or a query-path load. The suite: HNSWInstallGuardTests.swift.

import Testing
import Foundation
import Synchronization
import PersistenceKit
import PersistenceKitSQLite
@testable import SynapseKit

extension HNSWInstallGuardTests {
    /// Gate 11 (SPEC B-13h): each attempt takes a fresh flip
    /// epoch before its table read. The hook on the swap's first attempt opens
    /// and commits a publish flip of another model, which moves the flip epoch
    /// and leaves the swapped model's membership stamp as it was, so the first
    /// attempt abandons through the flip epoch alone. The second attempt reads
    /// the epoch again and installs. An attempt that reused an epoch read once
    /// for the whole loop would see the flip on every attempt and abandon all
    /// three.
    @Test("Gate 11: a publish flip that overtakes the swap's first rebuild attempt does not abandon the second")
    func swapRetryTakesFreshFlipEpochPerAttempt() async throws {
        let (storage, store, swapped) = try await stageSwap()
        let otherShadow = try await stageOtherShadow(store)
        let buildsBefore = await store.hnswBuildCount[Self.modelID] ?? 0

        let attempts = AttemptCounter()
        let stamps = StampRecord()
        await store._armHNSWInstallInterleave(at: .rebuild) { s in
            _ = await attempts.next()
            let before = await s._hnswMembershipStamp(for: Self.modelID)
            // The seam was cleared before this hook ran, so the other model's
            // own rebuild attempt inside this publish runs no hook and is not
            // counted.
            try await s.publishShadowGeneration(modelIDs: [Self.otherModelID])
            let after = await s._hnswMembershipStamp(for: Self.modelID)
            await stamps.record(before: before, after: after)
            // Count the swap's later attempts without interfering with them.
            await Self.armRebuildProbe(s, attempts, interfering: 0, vectors: [])
        }
        try await store.publishShadowGeneration(modelIDs: [Self.modelID])
        let attemptCount = await attempts.count

        let before = await stamps.before
        let after = await stamps.after
        #expect(before != nil && before == after,
            "gate 11: the other model's publish must leave the swapped model's membership stamp alone, so the first attempt abandons through the flip epoch; got \(String(describing: before)) then \(String(describing: after))")
        #expect(try await store.servingGeneration(for: Self.otherModelID) == otherShadow,
            "gate 11: the other model's flip must commit inside the first attempt")
        #expect(attemptCount == 2,
            "the other model's flip abandons the first attempt and the second installs; got \(attemptCount) attempts")
        #expect(await store.hnswIndexResident(for: Self.modelID),
            "gate 11: the second attempt's graph must be resident")
        #expect(await store.hnswBuildCount[Self.modelID] ?? 0 == buildsBefore + 1,
            "gate 11: exactly one attempt installs")
        let nodes = await store.hnswResidentNodeCounts(for: Self.modelID)
        #expect(nodes?.total == Self.count && nodes?.live == Self.count,
            "the installed graph must hold the swapped rows; got \(String(describing: nodes))")
        #expect(try await store.hnswGraphRowCount(for: Self.modelID) > 0,
            "gate 11: the installed graph is persisted")
        #expect(try await topHit(store, swapped["swapped-0"]!) == "swapped-0",
            "a swapped row must be the top hit of its own vector")
        try await expectServedFromGraph(store, "gate 11")
        await storage.close()
    }

    /// Gate 13 (SPEC B-13h): a query-path load whose table read a publish flip
    /// overtook installs no graph, even when the flip did not touch the loaded
    /// model's rows. The load takes the flip epoch before its table read; the
    /// publish of another model inside the load's interleave opens and closes a
    /// flip, which moves the epoch and leaves the loaded model's membership
    /// stamp and the flip window as they were. The install is refused through
    /// the epoch alone, no graph is resident, and the query is answered by the
    /// exact index with the exact top hits. The next query, taking the epoch
    /// afresh, loads the persisted topology: the refusal is for the overlap,
    /// not for the rows. A load that compared only the flips open at its
    /// install, and not the epoch, would install the graph here.
    ///
    /// The flip epoch is private to the store, so the test cannot read it; the
    /// unchanged membership stamp rules out every other guard, and the flip
    /// that committed inside the load is the only thing that moved.
    ///
    /// The other half of the guard, a flip still open at the install, needs a
    /// real flip held open across a query: `loadRefusesInstallWhilePublishFlipOpen`
    /// in ShadowSwapTests+FlipAndReclaimOverlap.swift drives one through its fault storage.
    @Test("Gate 13: a publish flip that overtakes a query-path load keeps the load's graph out and the exact index answers")
    func loadRefusesInstallAfterPublishFlipMovedEpoch() async throws {
        let (storage, store, vectors) = try await seed()
        let otherShadow = try await stageOtherShadow(store)
        // Drop the resident graph; the persisted topology stays in the table and
        // the next cosine query loads it.
        await store.evictFloatIndices()
        #expect(await !store.hnswIndexResident(for: Self.modelID),
            "setup: no graph may be resident before the load")
        #expect(try await store.hnswGraphRowCount(for: Self.modelID) > 0,
            "setup: the topology must be persisted")
        let buildsBefore = await store.hnswBuildCount[Self.modelID] ?? 0

        // The membership stamps on both sides of the publish the load's
        // interleave runs.
        let stamps = StampRecord()
        await store._armHNSWInstallInterleave(at: .load) { s in
            let before = await s._hnswMembershipStamp(for: Self.modelID)
            try await s.publishShadowGeneration(modelIDs: [Self.otherModelID])
            let after = await s._hnswMembershipStamp(for: Self.modelID)
            await stamps.record(before: before, after: after)
        }
        // The first cosine query runs the load and its interleaved publish.
        let probe = vectors["item-0"]!
        let hits = try await store.findNearestFloat(probe: probe, modelID: Self.modelID, limit: 5)

        let before = await stamps.before
        let after = await stamps.after
        #expect(before != nil && before == after,
            "gate 13: the other model's publish must leave the loaded model's membership stamp alone, so the flip epoch is the only guard that can refuse the install; got \(String(describing: before)) then \(String(describing: after))")
        #expect(try await store.servingGeneration(for: Self.otherModelID) == otherShadow,
            "gate 13: the other model's flip must commit inside the load")

        #expect(await !store.hnswIndexResident(for: Self.modelID),
            "gate 13: a load overtaken by a publish flip must not install its graph")
        #expect(hits.map(\.itemID) == exactCosineTop(vectors, probe, 5),
            "gate 13: the exact index must answer with the exact top hits; got \(hits.map(\.itemID))")
        #expect(hits.first?.itemID == "item-0", "the probe's own row must be the top hit")
        #expect(hits.allSatisfy { $0.generation == 0 },
            "only the serving generation may answer; got \(hits.map(\.generation))")

        // With no flip overlapping, the next query loads the persisted topology.
        _ = try await store.findNearestFloat(probe: probe, modelID: Self.modelID, limit: 5)
        try await expectServedFromGraph(store, "gate 13")
        #expect(await store.hnswBuildCount[Self.modelID] ?? 0 == buildsBefore,
            "gate 13: the graph must come from a load, never a rebuild")
        await storage.close()
    }
}
