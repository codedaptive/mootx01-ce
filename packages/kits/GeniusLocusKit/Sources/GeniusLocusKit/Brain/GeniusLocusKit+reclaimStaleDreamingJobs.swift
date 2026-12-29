
import Foundation
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitInMemory
import QueueKit
import SubstrateTypes
import LocusKit

public extension GeniusLocusKit {
    /// Reclaim stale "dreaming" cur jobs for `handle` after acquiring the dreaming
    /// DrainLease.
    ///
    /// Called by the `mootx01 dream` command immediately after it acquires the
    /// dreaming lease via `tryAcquire`. A successful acquire means the prior holder
    /// is dead (lease absent or stale > TTL = 15 s), so every "dreaming" cur row in
    /// the shared `queue.sqlite` is an orphan from a crashed prior dreamer. This
    /// method resets them to "new" so the dreaming cycle below re-processes them.
    ///
    /// Safety argument: `tryAcquire` succeeded, guaranteeing no OTHER drainer holds
    /// a fresh lease for the "dreaming" stream — so no live dreamer is processing
    /// these cur rows. The lease-TTL gate (15 s) is the structural guarantee; the
    /// caller must NEVER invoke this method without a prior successful `tryAcquire`.
    ///
    /// Non-fatal: a reclaim failure is logged but does not abort the dreaming cycle.
    /// The worst case is that orphaned jobs are not re-attempted in this run; the
    /// next dream invocation will find them still in "cur" and reclaim them then.
    func reclaimStaleDreamingJobs(for handle: EstateHandle) async {
        guard let queue = dreamingQueues[handle] else { return }
        do {
            let n = try await queue.reclaimInFlight(stream: StreamID(rawValue: "dreaming"))
            if n > 0 {
                GLKLog.kit.info(
                    "DreamingQueueAPI: reclaimed \(n) orphaned dreaming job(s) for estate \(handle.estateUUID, privacy: .public) — prior dreamer died mid-cycle")
            }
        } catch {
            GLKLog.kit.error(
                "DreamingQueueAPI: reclaimInFlight failed for estate \(handle.estateUUID, privacy: .public): \(error.localizedDescription, privacy: .public)")
        }
    }
}
