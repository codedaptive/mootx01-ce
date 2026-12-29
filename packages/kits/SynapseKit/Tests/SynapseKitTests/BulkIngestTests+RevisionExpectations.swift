// BulkIngestTests+RevisionExpectations.swift
//
// The shared assertions of the BulkIngestTests revision cases: one live slot after a revision, and the
// pre-publish state of a back-pressure flush. The suite: BulkIngestTests.swift; its helpers:
// BulkIngestTests+Fixtures.swift.

import Testing
import EngramLib
import PersistenceKit
import PersistenceKitSQLite
import Foundation
@testable import SynapseKit

extension BulkIngestTests {
    /// Pre-publish assertions for the back-pressure path, made before
    /// `publishResidentIndex`. The flush has already merged v2 into the resident
    /// snapshot, so one live slot holds v2 and the v2 probe finds it at distance
    /// 0. Without the flush the snapshot would still show only v1.
    func expectFlushedRevisionBeforePublish(_ store: VectorStore) async throws {
        let snap = await store.snapshotForTesting()
        let live = liveVersionedKeys(snap)
        let liveList = live.map { "modelVersion \($0.modelVersion)" }.joined(separator: " ")
        #expect(live.count == 1,
                "before publish: expected 1 live slot at (versioned, 0, test-model); got \(live.count): [\(liveList)]")
        #expect(live.first?.modelVersion == "2",
                "before publish: the live slot must hold modelVersion \"2\"; live slots: [\(liveList)]")

        let hits = try await store.findNearest(
            probe: Engram(blocks: 7, 0, 0, 0), modelID: "test-model", limit: 10)
        let hitList = hits.map { "\($0.itemID)@\($0.distance)" }.joined(separator: " ")
        #expect(hits.count == 1,
                "before publish: probe blocks 7 expected 1 hit, got \(hits.count): [\(hitList)]")
        #expect(hits.first?.distance == 0,
                "before publish: probe blocks 7 must hit the v2 slot at distance 0; hits: [\(hitList)]")
    }

    /// Post-write assertions, made after the final write or publish. Exactly
    /// one live slot may sit at ("versioned", 0, "test-model"), and it must carry
    /// modelVersion "2". The probe at the v2 payload (blocks 7) must return that
    /// one hit at distance 0. The probe at the v1 payload (blocks 0) must return
    /// the same single hit at distance 3, the popcount of blocks 7.
    func expectOneLiveRevisionSlot(_ store: VectorStore) async throws {
        let snap = await store.snapshotForTesting()
        let liveVersioned = liveVersionedKeys(snap)
        let liveTotal = (0..<Int(snap.count)).filter { !snap.isTombstoned($0) }.count
        let liveList = liveVersioned
            .map { "(\($0.itemID), \($0.vectorIndex), \($0.modelID), modelVersion \($0.modelVersion))" }
            .joined(separator: " ")
        #expect(liveVersioned.count == 1,
                "expected 1 live slot at (versioned, 0, test-model); got \(liveVersioned.count): [\(liveList)] (live slots in snapshot: \(liveTotal))")
        #expect(liveVersioned.first?.modelVersion == "2",
                "the live slot must hold the final modelVersion \"2\"; live slots: [\(liveList)]")

        let v2Hits = try await store.findNearest(
            probe: Engram(blocks: 7, 0, 0, 0), modelID: "test-model", limit: 10)
        let v2List = v2Hits.map { "\($0.itemID)@\($0.distance)" }.joined(separator: " ")
        #expect(v2Hits.count == 1,
                "probe blocks 7: expected 1 hit, got \(v2Hits.count): [\(v2List)]")
        #expect(v2Hits.first?.itemID == "versioned")
        #expect(v2Hits.first?.distance == 0)

        let v1Hits = try await store.findNearest(
            probe: Engram(blocks: 0, 0, 0, 0), modelID: "test-model", limit: 10)
        let v1List = v1Hits.map { "\($0.itemID)@\($0.distance)" }.joined(separator: " ")
        #expect(v1Hits.count == 1,
                "probe blocks 0: expected 1 hit, got \(v1Hits.count): [\(v1List)]")
        #expect(v1Hits.first?.distance == 3,
                "probe blocks 0 must reach the v2 slot at distance 3; hits: [\(v1List)]")
    }

    /// Post-write assertions for two `modelVersion "1"` records of one logical
    /// position, the second at Engram(7,0,0,0). One live slot must remain at
    /// ("versioned", 0, "test-model"), still at modelVersion "1". The probe at
    /// blocks 7 returns that slot at distance 0, and the probe at blocks 0 returns
    /// the same slot at distance 3, so only the later payload is searchable.
    func expectOneLiveSameVersionPayload(_ store: VectorStore) async throws {
        let snap = await store.snapshotForTesting()
        let live = liveVersionedKeys(snap)
        let liveList = live.map { "modelVersion \($0.modelVersion)" }.joined(separator: " ")
        #expect(live.count == 1,
                "expected 1 live slot at (versioned, 0, test-model); got \(live.count): [\(liveList)]")
        #expect(live.first?.modelVersion == "1",
                "the live slot must keep modelVersion \"1\"; live slots: [\(liveList)]")

        let atLast = try await store.findNearest(
            probe: Engram(blocks: 7, 0, 0, 0), modelID: "test-model", limit: 10)
        let atLastList = atLast.map { "\($0.itemID)@\($0.distance)" }.joined(separator: " ")
        #expect(atLast.count == 1,
                "probe blocks 7: expected 1 hit, got \(atLast.count): [\(atLastList)]")
        #expect(atLast.first?.distance == 0,
                "probe blocks 7 must hit the later payload at distance 0; hits: [\(atLastList)]")

        let atZero = try await store.findNearest(
            probe: Engram(blocks: 0, 0, 0, 0), modelID: "test-model", limit: 10)
        let atZeroList = atZero.map { "\($0.itemID)@\($0.distance)" }.joined(separator: " ")
        #expect(atZero.count == 1,
                "probe blocks 0: expected 1 hit, got \(atZero.count): [\(atZeroList)]")
        #expect(atZero.first?.distance == 3,
                "probe blocks 0 must reach the later payload at distance 3; hits: [\(atZeroList)]")
    }
}
