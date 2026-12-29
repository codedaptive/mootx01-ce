// reindexRequired.swift
// The reindex latch's one public function; the latch protocol and its rules are in
// CorpusReindexLatch.swift.

import Foundation
import OSLog
import PersistenceKit
import QueueKit
import SubstrateTypes

/// Request a full reindex on the caller's open queue. A set manifest flag
/// covers even a completed marker. Without LocusKit, only live jobs count.
/// Verify a best-effort send once; failed reads and stamp errors propagate.
public func reindexRequired(queue: QueueKit, storage: any Storage, now: Date) async throws {
    let hasManifest = try await storage.tableExists("manifest")
    if hasManifest, try await isReindexOwed(storage: storage) {
        latchLog.info("CorpusReindexLatch: rebuild already owed, skipping enqueue")
        return
    }

    func hasMarker() async throws -> Bool {
        if hasManifest { return try await queue.pendingCount(stream: reindexStreamID) > 0 }
        return try await !queue.liveJobs(stream: reindexStreamID).isEmpty
    }

    if try await !hasMarker() {
        // HLC node 0: upgrade-time stamping is not estate-scoped; an
        // arbitrary low node avoids colliding with the estate's own HLC
        // streams and still produces a monotone timestamp.
        let millis = max(0, EpochMillis.from(now))
        var hlc = HLCGenerator(nodeID: 0)
        let stamp = try sendHLC(&hlc, now: millis)
        let job = Job(
            id: JobID.generate(),
            streamID: reindexStreamID,
            submittedAt: stamp,
            priority: reindexJobPriority,
            payload: reindexJobPayload(),
            extensions: [:]
        )
        // A concurrent marker also satisfies the request, even if this send fails.
        try? await queue.send(job)
        guard try await hasMarker() else {
            print(
                "  · reindex not scheduled — daily maintenance will rebuild the index.\n"
                + "    Search results may be incomplete until it completes."
            )
            return
        }
    }

    if hasManifest {
        _ = try await storage.rowStore.upsert(
            table: "manifest",
            values: [
                "key": .text(reindexManifestKey),
                "value": .text("1")
            ],
            conflictColumns: ["key"]
        )
        latchLog.info(
            "CorpusReindexLatch: reindex latch set — job pending on 'reindex' stream"
        )
    }
}
