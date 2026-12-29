import Foundation
import CorpusKit
import LocusKit
import QueueKit

public extension GeniusLocusKit {

    /// Drain all currently-pending dreaming jobs for the estate addressed by
    /// `handle` and return one drawer-id array per drained job.
    ///
    /// Each inner array is the set of drawer ids from one `DreamingItem` — a
    /// single recall event that co-recalled ≥ 2 distinct drawers (spec §12.2).
    /// The caller (NeuronKit's `EstateDreamingReader`) forms co-recall pairs from
    /// these windows and bumps the per-pair count on the dreaming daemon.
    ///
    /// A single pass is performed over the currently-available dreaming jobs.
    /// The drain is non-exclusive (no DrainLease is held).
    /// Each claimed job is replied Done immediately so it does not re-appear on
    /// the next drain. If the dreaming queue has not been mounted for this estate
    /// yet (no external recall fired since open), returns an empty array.
    ///
    /// Errors from individual `reply` calls are captured and logged, never thrown —
    /// an already-completed job is a benign idempotency case.
    ///
    /// - Parameter handle: The open estate to drain.
    /// - Returns: An array of drawer-id arrays, one per drained dreaming job.
    ///   Empty when the queue is not mounted or has no pending jobs.
    func drainDreamingItems(for handle: EstateHandle) async throws -> [[String]] {
        // A recall's cached fetch never outlives this write: bumped at entry and exit.
        bumpRecallGeneration(handle)
        defer { bumpRecallGeneration(handle) }
        // Guard: queue must be mounted (ensureDreamingQueue is internal to GLK;
        // the queue is mounted lazily on the first external recall).
        guard dreamingQueues[handle] != nil else { return [] }
        let queue = dreamingQueues[handle]!

        // Drain the "dreaming" stream — claims available pending jobs.
        let streamID = StreamID(rawValue: "dreaming")
        let leases: [(job: Job, sessionID: SessionID)]
        do {
            leases = try await queue.drain(stream: streamID, limit: QueueClaim.defaultBatchLimit)
        } catch {
            // drain failure is non-fatal: no items returned, caller gets empty windows.
            GLKLog.kit.error(
                "DreamingReads: drain failed for estate \(handle.estateUUID, privacy: .public): \(error.localizedDescription, privacy: .public)"
            )
            return []
        }

        guard !leases.isEmpty else { return [] }

        // Decode payloads and collect Job IDs for batch reply-Done.
        var windows: [[String]] = []
        var completions: [(jobID: JobID, status: ObservationStatus)] = []
        completions.reserveCapacity(leases.count)

        let decoder = JSONDecoder()
        for (job, _) in leases {
            if let item = try? decoder.decode(DreamingItem.self, from: job.payload) {
                windows.append(item.drawerIds)
            } else {
                // Corrupt payload: skip but still reply Done to consume the job.
                GLKLog.kit.error(
                    "DreamingReads: failed to decode DreamingItem payload for job \(job.id.rawValue, privacy: .public)"
                )
            }
            completions.append((jobID: job.id, status: .done))
        }

        do {
            try await queue.reply(batch: completions)
        } catch {
            GLKLog.kit.error(
                "DreamingReads: batch reply-Done failed for estate \(handle.estateUUID, privacy: .public): \(error.localizedDescription, privacy: .public)"
            )
        }

        return windows
    }
}
