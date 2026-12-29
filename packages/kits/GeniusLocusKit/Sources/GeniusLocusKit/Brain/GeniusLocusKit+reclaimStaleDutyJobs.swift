
import Foundation
import MootProductIdentity
import OSLog
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitInMemory
import QueueKit
import SubstrateTypes
import LocusKit

public extension GeniusLocusKit {
    /// Reclaim the in-flight ("cur") duty jobs no live process holds, on
    /// every duty stream: the same lease-aware reclaim the mount runs
    /// (`reclaimDutyClaims`). A stream whose claim lease another live holder
    /// has keeps its claims; the others are reset to "new", so the next
    /// settle pass pays them. Returns the count reclaimed (0 when the mount
    /// already reclaimed them).
    ///
    /// - Throws: `GeniusLocusKitError.estateNotOpen` for a handle not in the
    ///   registry (closed, never opened on this kit, or mid-close);
    ///   otherwise if the duty queue
    ///   cannot be mounted.
    public func reclaimStaleDutyJobs(for handle: EstateHandle) async throws -> Int {
        _ = try estate(for: handle)
        let (queue, _) = try await ensureDreamingQueue(for: handle)
        return await reclaimDutyClaims(handle, queue: queue)
    }
}
