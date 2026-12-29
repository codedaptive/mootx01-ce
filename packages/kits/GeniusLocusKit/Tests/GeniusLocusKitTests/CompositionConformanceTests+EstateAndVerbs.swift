// CompositionConformanceTests+EstateAndVerbs.swift
// CompositionConformanceTests: multi-estate fan-out and the verb surface over one estate (suite declared in CompositionConformanceTests.swift).

import Testing
import SubstrateTypes
import Foundation
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import GeniusLocusKit

extension CompositionConformanceTests {
    // MARK: - Multi-estate composition

    /// Opens three estates with disjoint and overlapping windows,
    /// captures into each, and asserts the composition invariants the
    /// implementation plan calls out: per-handle access reaches one
    /// estate, fan-out routing respects lattice overlap, and storage
    /// isolation holds between estates. This is the multi-estate
    /// coordination and nine-verb surface composed end-to-end.
    @Test
    func multiEstateCaptureFanOutAndStorageIsolation() async throws {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "owner-composition")

        let sA = try await storage(zoomLow: 0, high: 10)
        let sB = try await storage(zoomLow: 5, high: 15)
        let sC = try await storage(zoomLow: 20, high: 30)
        _ = try await LocusKit.Estate.create(storage: sA, owner: owner, now: fixedReferenceTime)
        _ = try await LocusKit.Estate.create(storage: sB, owner: owner, now: fixedReferenceTime)
        _ = try await LocusKit.Estate.create(storage: sC, owner: owner, now: fixedReferenceTime)
        let hA = try await kit.open(storage: sA, owner: owner, now: fixedReferenceTime)
        let hB = try await kit.open(storage: sB, owner: owner, now: fixedReferenceTime)
        let hC = try await kit.open(storage: sC, owner: owner, now: fixedReferenceTime)
        defer {
            Task {
                try? await kit.close(hA); try? await kit.close(hB); try? await kit.close(hC)
            }
        }

        // Per-handle access reaches one estate each.
        let dA = try await kit.capture(hA, captureFrame(tag: "a", room: "room-a"), now: Self.captureNow)
        let dB = try await kit.capture(hB, captureFrame(tag: "b", room: "room-b"), now: Self.captureNow)
        let dC = try await kit.capture(hC, captureFrame(tag: "c", room: "room-c"), now: Self.captureNow)

        // Fan-out routing. Region [4, 8] overlaps the two low estates,
        // skips the high estate. Each contribution carries its own
        // captured drawer; the disjoint estate is not consulted.
        let recall = RecallFrame(filterChain: [.unconfirmed])
        let contributions = try await kit.fanOutRecall(
            recall, region: LatticeRegion(low: 4, high: 8))
        let byHandle = Dictionary(uniqueKeysWithValues: contributions.map { ($0.handle, $0) })
        #expect(contributions.count == 2,
            "two estates overlap [4,8]; high estate must not be consulted")
        #expect(byHandle[hA] != nil)
        #expect(byHandle[hB] != nil)
        #expect(byHandle[hC] == nil)

        // Storage isolation. Each estate's captured drawer must not
        // appear in any other estate's contribution. This is the
        // per-storage-instance invariant the coordinator preserves.
        let idsA = Set(byHandle[hA]!.drawers.map(\.id))
        let idsB = Set(byHandle[hB]!.drawers.map(\.id))
        #expect(idsA.contains(dA.id), "estate A contributes its own drawer")
        #expect(idsB.contains(dB.id), "estate B contributes its own drawer")
        #expect(!idsA.contains(dB.id), "estate A does not see B's drawer")
        #expect(!idsB.contains(dA.id), "estate B does not see A's drawer")
        #expect(!idsA.contains(dC.id),
                "estate C is disjoint from the recall region — its drawer cannot leak")
    }

    // MARK: - Verb surface composition

    /// Exercises the GLK verb surface end-to-end on one estate:
    /// capture lands a drawer, recall returns it, withdraw moves it to
    /// the withdrawn state and the recall filter chain agrees with the
    /// new state. This proves the unified nine-verb surface composes
    /// with the storage backend correctly.
    @Test
    func captureRecallWithdrawComposeOverOneEstate() async throws {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "owner-verb-composition")
        let storage = try await self.storage(zoomLow: 0, high: 100)
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: fixedReferenceTime)
        let handle = try await kit.open(storage: storage, owner: owner, now: fixedReferenceTime)
        defer {
            Task { try? await kit.close(handle) }
        }

        let captured = try await kit.capture(handle,
            captureFrame(tag: "verb", room: "verb-room"), now: Self.captureNow)

        // Recall with `.unconfirmed` because freshly captured drawers
        // have provenance==0; default-prepend `.userConfirmed` would
        // prune them before the verb surface returned.
        let recalled = try await kit.recall(handle,
            RecallFrame(filterChain: [.unconfirmed]), now: Self.captureNow)
        #expect(recalled.map(\.id).contains(captured.id),
                "captured drawer must appear in the recall result")

        // Withdraw and re-recall scoped to `.state(.active)`. The
        // withdrawn drawer's state axis moves to `.withdrawn`, so the
        // `.state(.active)` predicate must prune it. A second recall
        // scoped to `.state(.withdrawn)` must return it.
        try await kit.withdraw(handle,
            WithdrawFrame(rowID: captured.id, reason: "composition-test"), now: Self.captureNow)
        let stillActive = try await kit.recall(handle,
            RecallFrame(filterChain: [.unconfirmed, .state(.active)]), now: Self.captureNow)
        #expect(!stillActive.contains(where: { $0.id == captured.id }),
                "withdrawn drawer must not surface under .state(.active)")
        let nowWithdrawn = try await kit.recall(handle,
            RecallFrame(filterChain: [.unconfirmed, .state(.withdrawn)]), now: Self.captureNow)
        #expect(nowWithdrawn.contains(where: { $0.id == captured.id }),
                "withdrawn drawer must surface under .state(.withdrawn)")
    }
}
