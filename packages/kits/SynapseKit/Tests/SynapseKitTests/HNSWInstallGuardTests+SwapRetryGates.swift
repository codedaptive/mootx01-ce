// HNSWInstallGuardTests+SwapRetryGates.swift
//
// Gates 8, 9, 10 and 12: publishShadowGeneration retries a rebuild the install
// guard abandoned, three attempts in all. The suite: HNSWInstallGuardTests.swift.

import Testing
import Foundation
import Synchronization
import PersistenceKit
import PersistenceKitSQLite
@testable import SynapseKit

extension HNSWInstallGuardTests {
    /// Gate 8 (SPEC B-13h): the second attempt takes a fresh
    /// stamp, reads the write, and installs and persists a graph that holds it.
    @Test("Gate 8: a write that overtakes the swap's first rebuild attempt is held by the second attempt's graph")
    func swapRetriesRebuildAfterInterleavedWrite() async throws {
        let swap = try await swapWithProbe(interfering: 1)
        let store = swap.store
        #expect(swap.attempts == 2,
            "the write abandons the first attempt and the second installs; got \(swap.attempts) attempts")
        #expect(await store.hnswIndexResident(for: Self.modelID),
            "gate 8: the second attempt's graph must be resident")
        #expect(await store.hnswBuildCount[Self.modelID] ?? 0 == swap.buildsBefore + 1,
            "gate 8: exactly one attempt installs")
        let nodes = await store.hnswResidentNodeCounts(for: Self.modelID)
        #expect(nodes?.total == Self.count + 1 && nodes?.live == Self.count + 1,
            "the installed graph must hold the swapped rows and the interleaved write; got \(String(describing: nodes))")
        #expect(try await store.hnswGraphRowCount(for: Self.modelID) > 0,
            "gate 8: the installed graph is persisted")

        #expect(try await topHit(store, attemptVector(1)) == "written-during-attempt-1",
            "the write committed during the first attempt must be the top hit of its own vector")
        try await expectServedFromGraph(store, "gate 8")
        #expect(try await topHit(store, swap.swapped["swapped-0"]!) == "swapped-0",
            "a swapped row must be the top hit of its own vector")
        await swap.storage.close()
    }

    /// Gate 9 (SPEC B-13h): no graph is installed or persisted,
    /// and the exact index answers every query correctly: the new
    /// generation's rows, the three written rows among them, and no retired row.
    @Test("Gate 9: a write that overtakes every rebuild attempt ends the swap after three, on the exact index")
    func swapFallsToExactIndexAfterThreeAbandonedRebuilds() async throws {
        let swap = try await swapWithProbe(interfering: Self.probeCap)
        let store = swap.store
        #expect(swap.attempts == 3, "the swap must stop after three attempts; got \(swap.attempts) attempts")
        #expect(!(await store.hnswIndexResident(for: Self.modelID)),
            "gate 9: no attempt may install a graph")
        #expect(await store.hnswBuildCount[Self.modelID] ?? 0 == swap.buildsBefore,
            "gate 9: no attempt installs")
        #expect(try await store.hnswGraphRowCount(for: Self.modelID) == 0,
            "gate 9: no graph is persisted for the new generation, and the retired one's rows are deleted")

        for n in 1...3 {
            #expect(try await topHit(store, attemptVector(n)) == "written-during-attempt-\(n)",
                "the write committed during attempt \(n) must be the top hit of its own vector")
        }
        #expect(try await topHit(store, swap.swapped["swapped-0"]!) == "swapped-0",
            "a swapped row must be the top hit of its own vector")
        let servingGen = try await store.servingGeneration(for: Self.modelID)
        let all = try await store.findNearestFloat(
            probe: swap.swapped["swapped-0"]!, modelID: Self.modelID, limit: Self.count + 10)
        #expect(all.count == Self.count + 3,
            "every row of the new generation must answer; got \(all.map(\.itemID))")
        #expect(all.allSatisfy { !$0.itemID.hasPrefix("item-") && $0.generation == servingGen },
            "only the new generation may be served; got \(all.map(\.itemID))")
        #expect(!(await store.hnswIndexResident(for: Self.modelID)),
            "gate 9: the query path must not build a graph")
        #expect(await store.floatIndexResident(for: Self.modelID),
            "gate 9: the exact index must answer the queries")
        await swap.storage.close()
    }

    /// Gate 10 (SPEC B-13h): a swap whose first rebuild attempt
    /// installs runs no other attempt.
    @Test("Gate 10: a swap whose first rebuild attempt installs runs one attempt only")
    func swapWithoutInterferenceRunsOneRebuild() async throws {
        let swap = try await swapWithProbe(interfering: 0)
        let store = swap.store
        #expect(swap.attempts == 1, "an attempt that installs ends the swap; got \(swap.attempts) attempts")
        #expect(await store.hnswIndexResident(for: Self.modelID),
            "gate 10: the first attempt's graph must be resident")
        #expect(await store.hnswBuildCount[Self.modelID] ?? 0 == swap.buildsBefore + 1,
            "gate 10: exactly one attempt installs")
        let nodes = await store.hnswResidentNodeCounts(for: Self.modelID)
        #expect(nodes?.total == Self.count && nodes?.live == Self.count,
            "the installed graph must hold the swapped rows; got \(String(describing: nodes))")
        #expect(try await topHit(store, swap.swapped["swapped-0"]!) == "swapped-0",
            "a swapped row must be the top hit of its own vector")
        try await expectServedFromGraph(store, "gate 10")
        await swap.storage.close()
    }

    // MARK: - Gate 12: the third and last attempt installs

    /// Gate 12 (SPEC B-13h): a write overtakes
    /// each of the swap's first two rebuild attempts, so both abandon. The
    /// third attempt is the last the swap makes; it takes a fresh stamp,
    /// reads both writes, and installs and persists a graph that holds them,
    /// and the next query is served from that graph. A swap that made fewer
    /// than three attempts, or whose last attempt could not install, ends on
    /// the exact index instead.
    @Test("Gate 12: writes that overtake the swap's first two rebuild attempts are held by the third attempt's graph")
    func swapInstallsGraphOnThirdAttemptAfterTwoAbandons() async throws {
        let swap = try await swapWithProbe(interfering: 2)
        let store = swap.store
        #expect(swap.attempts == 3,
            "the writes abandon the first two attempts and the third installs; got \(swap.attempts) attempts")
        #expect(await store.hnswIndexResident(for: Self.modelID),
            "gate 12: the third attempt's graph must be resident")
        #expect(await store.hnswBuildCount[Self.modelID] ?? 0 == swap.buildsBefore + 1,
            "gate 12: exactly one attempt installs")
        let nodes = await store.hnswResidentNodeCounts(for: Self.modelID)
        #expect(nodes?.total == Self.count + 2 && nodes?.live == Self.count + 2,
            "the installed graph must hold the swapped rows and both interleaved writes; got \(String(describing: nodes))")
        #expect(try await store.hnswGraphRowCount(for: Self.modelID) > 0,
            "gate 12: the installed graph is persisted")

        for n in 1...2 {
            #expect(try await topHit(store, attemptVector(n)) == "written-during-attempt-\(n)",
                "the write committed during attempt \(n) must be the top hit of its own vector")
        }
        try await expectServedFromGraph(store, "gate 12")
        #expect(try await topHit(store, swap.swapped["swapped-0"]!) == "swapped-0",
            "a swapped row must be the top hit of its own vector")
        await swap.storage.close()
    }
}
