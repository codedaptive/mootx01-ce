import CorpusKit
import Foundation
import LocusKit
import QueueKit
import SynapseKit
import SubstrateTypes

extension GeniusLocusKit {
    /// Rebuild the current container tree from all supported serving source lanes.
    /// The checkpoint is the publication marker; a changed source roster,
    /// rewrite, re-bin, or expunge makes a query refuse the old row. Runs
    /// `rebuildAllContainerCentroidLanes`, so a stale handle (closed, never
    /// opened on this kit, or mid-close) throws its
    /// `GeniusLocusKitError.estateNotOpen` before anything is read or written.
    public func rebuildContainerCentroids(_ handle: EstateHandle, now: Date,
                                          maxSources: Int = 10_000_000) async throws -> ContainerBuildReport {
        return try await rebuildAllContainerCentroidLanes(handle, now: now, maxSources: maxSources)
    }
}
