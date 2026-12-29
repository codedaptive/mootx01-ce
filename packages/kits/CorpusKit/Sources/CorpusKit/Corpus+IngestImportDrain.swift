// Corpus+IngestImportDrain.swift
//
// The discrete bulk-import drain of the Corpus ingest queue
// (overview: Corpus+IngestEnqueue.swift).

import Foundation
import OSLog
import QueueKit

public extension Corpus {

    // MARK: - Import drain (discrete bulk-import worker)

    /// Drain the IMPORT stream once — the discrete bulk-import twin of
    /// `drainIngestQueueOnce`. Claims only `"import"` jobs and ingests them via
    /// `ingestBatchImport` (chunk + BM25 + counts — no bootstrap train, no embed,
    /// so no deferred-vector-index window and no publish). No `onEncoded`
    /// callback either: per-batch room rollups are exactly the O(N²) the import
    /// path defers to the one `rollupAllMerkleRoots` pass at the import tail.
    @discardableResult
    func drainImportQueueOnce() async throws -> Int {
        // Drain through the import worker's OWN connection (file-level
        // arbitration with the encode worker); fall back to the shared facade
        // only for in-memory estates (no real transactions there).
        guard let queue = importQueue ?? ingestQueue else { return 0 }
        let batch = try await queue.drain(stream: Self.importStreamID, limit: Self.ingestDrainClaimLimit)
        guard !batch.isEmpty else { return 0 }
        let batchSession = batch[0].sessionID

        var items: [(text: String, sourceID: String, now: Date)] = []
        var itemJobs: [Job] = []
        items.reserveCapacity(batch.count)
        itemJobs.reserveCapacity(batch.count)
        for (job, _) in batch {
            guard let ij = try? IngestJob.from(job: job) else {
                try? await queue.reply(to: job.id, status: .blocked, artifacts: [])
                continue
            }
            guard !ij.text.isEmpty else {
                try? await queue.reply(to: job.id, status: .done, artifacts: [])
                continue
            }
            items.append((ij.text, ij.sourceID, ij.capturedAt))
            itemJobs.append(job)
        }
        if !items.isEmpty {
            do {
                try await ingestBatchImport(items)
                for item in items { refusedIngest[item.sourceID] = nil }
                // Same session-fast-path/per-job-fallback completion contract as
                // the encode drain.
                let completed = try await queue.reply(session: batchSession, status: .done)
                if completed == 0 {
                    let completions = itemJobs.map {
                        (jobID: $0.id, status: ObservationStatus.done)
                    }
                    _ = try? await queue.reply(batch: completions)
                }
            } catch {
                // Batch failed — per-job at-least-once fallback (idempotent:
                // content-addressed chunk ids make re-ingest harmless). A permanent
                // refusal reaches each job's own attempt, which replies `.blocked`
                // once and records it without retrying.
                corpusIngestLog.error(
                    "ingestBatchImport failed: \(error, privacy: .public) — falling back to per-job import ingest")
                for job in itemJobs {
                    await ingestOneImportAndReply(job: job, on: queue)
                }
            }
        }
        return batch.count
    }

    /// One pass of the IMPORT drain loop — the discrete bulk-import twin of
    /// `ingestDrainPass`. Same shape: the claim gate asked at the pass start and
    /// again right before the claim, a no at either taking the refused pass;
    /// lease-guarded single drainer, on-mount crash-recovery reclaim, poll
    /// cadence. Differences: claims the `"import"`
    /// stream, ingests via `ingestBatchImport` (chunk + BM25 — no embed), and has
    /// NO vector-index publish step (the import drain writes no vectors; the
    /// import cycle's tail `reindex` embeds + publishes once). Cold start: a
    /// crash mid-import leaves durable "cur" rows; the first lease acquire here
    /// reclaims them to "new" and the import resumes where it died.
    internal func importDrainPass(_ input: DrainLoopState) async -> (state: DrainLoopState, pause: Duration) {
        if await DrainClaimGate.refuses(claimGate) {
            return DrainClaimGate.refusedPass(input, lease: importDrainLease)
        }
        var state = input
        if let lease = importDrainLease {
            let now = Date()
            let refreshDue = state.heldLeaseAt.map {
                now.timeIntervalSince($0) >= DrainLease.heartbeatInterval
            } ?? true
            if refreshDue {
                let entering = DrainLoopState.enteredHolding(state, now: now)
                if lease.tryAcquire(now: now) {
                    state.heldLeaseAt = now
                    if entering, let queue = importQueue ?? ingestQueue {
                        do {
                            let n = try await queue.reclaimInFlight(stream: Self.importStreamID)
                            if n > 0 {
                                corpusIngestLog.info(
                                    "import drain lease acquired: reclaimed \(n) orphaned in-flight job(s) — prior import drainer died mid-ingest")
                            }
                        } catch {
                            corpusIngestLog.error(
                                "import drain lease acquired: reclaimInFlight failed: \(error, privacy: .public)")
                        }
                    }
                } else {
                    // Another process holds a fresh import lease — warm standby.
                    state.heldLeaseAt = nil
                    return (state, .seconds(3))
                }
            } else if let held = state.heldLeaseAt, now.timeIntervalSince(held) >= DrainLease.heartbeatInterval {
                lease.heartbeat(now: now)
                state.heldLeaseAt = now
            }
        }
        if await DrainClaimGate.refusesClaim(claimGate, at: .corpusImport) {
            return DrainClaimGate.refusedPass(state, lease: importDrainLease)
        }
        do {
            let drained = try await drainImportQueueOnce()
            if drained > 0 { return (state, .zero) }  // spin-drain the rest of the burst
        } catch {
            corpusIngestLog.error("import drain loop error: \(error, privacy: .public)")
        }
        return (state, .milliseconds(15))
    }
}
