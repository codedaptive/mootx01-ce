import CorpusKit
import Foundation
import LocusKit
import QueueKit
import SynapseKit
import SubstrateTypes

extension GeniusLocusKit {
    /// Rebuild every container-centroid lane from the estate's active drawers.
    /// The drawers are read once, a page at a time in id order, and folded as
    /// read; a rebuild that would pass `maxSources` throws `CancellationError`
    /// at that page (member rows it already wrote name an incarnation no lane
    /// row holds, so they are inert). The host's
    /// `CentroidRebuildProgressObserver` hears every 10,000 sources. A stale
    /// handle (closed, never opened on this kit, or mid-close) throws
    /// `GeniusLocusKitError.estateNotOpen` before anything is read or written.
    public func rebuildAllContainerCentroidLanes(_ handle: EstateHandle, now: Date,
                                                maxSources: Int = 10_000_000) async throws -> ContainerBuildReport {
        _ = try estate(for: handle)
        // A rebuild rewrites a member row per (source, ancestor, lane): millions
        // of rows on a large estate, so its checkpoints are deferred like a
        // duty batch's (a no-op nesting when the drain already deferred them).
        return try await withDeferredDutyCheckpoints(handle) { [self] in
            try await updateLaneCentroids(handle, sourceIDs: [], removing: false, rebuild: true, keyed: false,
                                          now: now, maxSources: maxSources)
        }
    }
}
