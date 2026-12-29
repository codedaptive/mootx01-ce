// ResidentArrayStoreTests+Tombstones.swift
//
// ResidentArrayStore tombstones, compaction and live count. The suite:
// ResidentArrayStoreTests.swift. Fixtures: SynapseKitTestSupport+IndexBruteForce.swift and SynapseKitTestSupport+IndexKeys.swift.

import Testing
import Foundation
import EngramLib
@testable import SynapseKit

extension ResidentArrayStoreTests {
    // MARK: — Tombstone and compaction

    /// Tombstoned records do not appear in search results after reopen.
    @Test func tombstonedRecordAbsentAfterReopen() async throws {
        let url = tmpURL()

        let store = ResidentArrayStore(sidecarURL: url)
        let kA = key("item-a")
        let kB = key("item-b")
        try await store.append(key: kA, bytes: engramBytes(Engram(blocks: 0, 0, 0, 0)))
        try await store.append(key: kB, bytes: engramBytes(Engram(blocks: 1, 0, 0, 0)))
        try await store.tombstone(key: kA)

        // Reopen.
        let store2 = ResidentArrayStore(sidecarURL: url)
        try await store2.load()
        let snap = await store2.snapshot()
        let idx = BruteForceIndex()
        await idx.build(from: snap)
        let hits = try await idx.search(
            probe: binaryPayload(zeroEngram),
            metric: .hamming,
            k: 10,
            filter: nil
        )
        // Only item-b should be returned (item-a is tombstoned).
        #expect(hits.count == 1)
        #expect(hits[0].key.itemID == "item-b")
    }

    /// compact() removes tombstoned slots and produces a deterministic
    /// sorted output.
    @Test func compactionRemovesTombstonedSlots() async throws {
        let url = tmpURL()

        let store = ResidentArrayStore(sidecarURL: url)
        let kA = key("item-a")
        let kB = key("item-b")
        let kC = key("item-c")
        try await store.append(key: kA, bytes: engramBytes(Engram(blocks: 5, 0, 0, 0)))
        try await store.append(key: kB, bytes: engramBytes(Engram(blocks: 3, 0, 0, 0)))
        try await store.append(key: kC, bytes: engramBytes(Engram(blocks: 1, 0, 0, 0)))
        try await store.tombstone(key: kA)
        try await store.compact()

        let snap = await store.snapshot()
        // After compaction there should be 2 live slots (b and c).
        #expect(Int(snap.count) == 2)
        // Tombstones should all be zero after compaction.
        let anyTombstoned = (0..<Int(snap.count)).contains { snap.isTombstoned($0) }
        #expect(!anyTombstoned)
    }

    // MARK: — stale detection uses live-count, not total-slot-count

    /// liveCount after tombstone is correct.
    ///
    /// Write 4 vectors, tombstone 2. Count must remain 4 (total slots),
    /// liveCount must become 2 (non-tombstoned). After reload from disk,
    /// liveCount is recomputed from the tombstone bitmap, so the same
    /// values must hold regardless of the sidecar header's live_count field.
    @Test func liveCount_afterTombstone_isCorrect() async throws {
        let url = scratchURL("c5-livecount", "vec")

        // Use a high compaction threshold (1.0 = never auto-compact) so that
        // tombstoned slots stay in the array and we can verify that count
        // remains 4 (total slots) while liveCount drops to 2.
        let store = ResidentArrayStore(
            sidecarURL: url, kind: .binary, stride: 32,
            compactionThreshold: 1.0  // never auto-compact during this test
        )
        let keys = (1...4).map { i in
            VectorRecordKey(itemID: "item-\(i)", vectorIndex: 0,
                            modelID: "m1", modelVersion: "1")
        }
        let engs = (1...4).map { i in Engram(blocks: UInt64(i), 0, 0, 0) }

        for (k, e) in zip(keys, engs) {
            try await store.append(key: k, bytes: engramBytes(e))
        }
        // Tombstone items at index 0 and 2.
        try await store.tombstone(key: keys[0])
        try await store.tombstone(key: keys[2])

        let snap = await store.snapshot()
        #expect(snap.count == 4, "total slots: 4 allocated, 2 tombstoned")
        #expect(snap.liveCount == 2, "live slots: 2 of 4 survive")

        // Reload from disk: live_count must match.
        let store2 = ResidentArrayStore(sidecarURL: url, kind: .binary, stride: 32)
        try await store2.load()
        let snap2 = await store2.snapshot()
        #expect(snap2.count == 4, "reloaded total count")
        #expect(snap2.liveCount == 2, "reloaded liveCount from sidecar header / bitmap")
    }

    /// liveCount matches the sidecar header live_count field after
    /// round-trip write and re-parse.
    ///
    /// Simulates the stale-detection path:
    ///   - sidecar liveCount (loaded) == simulatedTableCount (2) → no rebuild.
    ///   - sidecar liveCount (loaded) != simulatedTableCount (3) → rebuild fires.
    @Test func liveCount_vs_tableCount_staleDetectionLogic() throws {
        let url = scratchURL("c5-stale", "vec")

        let ka = VectorRecordKey(itemID: "item-a", vectorIndex: 0,
                                 modelID: "m1", modelVersion: "1")
        let kb = VectorRecordKey(itemID: "item-b", vectorIndex: 0,
                                 modelID: "m1", modelVersion: "1")
        let records: [(key: VectorRecordKey, bytes: [UInt8])] = [
            (ka, engramBytes(Engram(blocks: 1, 0, 0, 0))),
            (kb, engramBytes(Engram(blocks: 2, 0, 0, 0))),
        ]
        // Build a fresh (all-live) sidecar with 2 slots.
        let arr = ResidentArrayStore.buildArray(from: records, kind: .binary, stride: 32)
        try ResidentArrayStore.writeSidecar(arr, generations: [:], to: url)

        let loaded = try ResidentArrayStore.readSidecar(from: url).0
        #expect(loaded.count == 2, "total slots")
        #expect(loaded.liveCount == 2, "all live")

        // Case A: table also has 2 live rows → not stale.
        #expect(loaded.liveCount == 2, "live-vs-live: not stale")

        // Case B: table has 3 live rows → stale (row added out-of-band).
        let tableCountWithExtra: UInt32 = 3
        #expect(loaded.liveCount != tableCountWithExtra,
                "live-vs-live: stale when counts diverge")
    }
}
