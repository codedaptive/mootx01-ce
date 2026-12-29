import Foundation
import GeniusLocusKitTestSupport
import LocusKit
import PersistenceKit
import PersistenceKitSQLite
import Testing
@testable import CorpusKit
@testable import GeniusLocusKit

// DrainCheckpointTests: a coalesced room rollup lands the roots a full Merkle recompute computes.

extension DrainCheckpointTests {
    /// Twin of AriaMcpKit Rust `a_coalesced_room_rollup_lands_the_full_recompute_roots`.
    @Test("a coalesced room rollup lands the roots a full recompute computes")
    func coalescedRoomRollupMatchesAFullRecompute() async throws {
        // The claim bound is read by the drain worker the estate open mounts,
        // so it is bound around the open.
        try await CorpusContentEngine.$contentDrainClaimLimitForTests.withValue(16) {
            let root = FileManager.default.temporaryDirectory.appendingPathComponent("room-rollup-\(UUID().uuidString)")
            defer { try? FileManager.default.removeItem(at: root) }
            let (kit, handle) = try await openDrainEstate(root, drawers: 10, now: Self.now)
            try await encodeAll(kit, handle)
            // Start from roots a full recompute set: the provisioned wings' hint
            // drawers never ride the encode stream, so only a recompute roots them.
            try await kit.estate(for: handle).recomputeAllMerkleRoots(now: Self.now)
            // The pending key reads "0" after the burst only if a batch of the
            // burst deferred the rollup ("1") and a later claim landed it ("0"):
            // a value neither write makes shows the first burst's writes no more.
            try await kit.estate(for: handle).setMeta(key: GeniusLocusKit.roomRollupPendingMetaKey, value: "none")
            // The pending key shows a deferral and a later landing, not that the
            // claim bound made the passes. So record the size of every drain
            // pass of the second burst, through GLK's own
            // rider, which still runs after the record so the rollup lands.
            let corpus = try #require(await kit.corpusKits[handle])
            let rider = await corpus.onEncoded
            let passes = PassSizes()
            await corpus.setOnEncoded { ids, session, at in
                await passes.add(ids.count)
                await rider?(ids, session, at)
            }
            // A second burst into the same rooms, one capture of one drawer more
            // than a drain pass claims (16, bound above), so its first batch
            // leaves jobs pending and defers the rollup to the last.
            let frames = (0..<17).map { i in
                CaptureFrame(content: "second burst drawer \(i) harbour ferry tide", channel: .typed,
                    room: "room-\(i % 10)", latticeAnchor: .udc("000"), addedBy: "drain",
                    embeddingModelID: "deterministic", sensitivity: .normal, wing: "bench")
            }
            _ = try await kit.captureBatch(handle, frames, now: Self.now.addingTimeInterval(1_200))
            try await encodeAll(kit, handle)
            // 17 drawers at a claim bound of 16: at least two passes, the
            // largest exactly 16. Unbounded, the passes would be [17].
            let sizes = await passes.sizes
            #expect(sizes.count > 1, "the 17-drawer burst drained in one pass \(sizes): the claim bound was not taken")
            #expect(sizes.max() == 16, "pass sizes \(sizes): the largest claim must be the bound, 16")
            let estate = try await kit.estate(for: handle)
            #expect(try await estate.meta(key: GeniusLocusKit.roomRollupPendingMetaKey) == "0",
                "a batch deferred the rollup and a later claim landed it: the pending key still does not read 0")
            let rolled = try await merkleRoots(estate)
            #expect(rolled.values.filter { $0 != "nil" }.count >= 12, "estate, wing and rooms carry roots")
            try await estate.recomputeAllMerkleRoots(now: Self.now)
            #expect(rolled == (try await merkleRoots(estate)), "the coalesced roots are the full recompute's")
            try await kit.close(handle)
        }
    }
}
