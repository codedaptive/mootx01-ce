import CorpusKit
import Foundation
import LocusKit
import QueueKit
import SynapseKit
import SubstrateTypes

extension GeniusLocusKit {
    /// Call after completed vector writes. Stored membership supplies old ancestry;
    /// verified prior vectors subtract, otherwise the affected lane needs a rebuild.
    ///
    /// - Parameter freshlyEncoded: `true` only when every id was just encoded
    ///   under its current content and placement: a new capture, a batch of
    ///   newly encoded drawers, or a re-encode after `removeContainerCentroidSources`.
    ///   Such a source can only sit in the containers its ancestry and lanes
    ///   name now, so the fold reads just those lane rows and member rows by
    ///   key. `false` first reads every member row of each source by prefix
    ///   to find the containers that already hold it, which a moved or
    ///   re-parented drawer needs because its old containers are not
    ///   derivable from its current ancestry. Either way the cost is
    ///   proportional to the batch and its memberships, never to the size of
    ///   a container or the number of containers.
    /// - Throws: `GeniusLocusKitError.estateNotOpen` for a stale handle
    ///   (closed, never opened on this kit, or mid-close), which marks nothing; any
    ///   other fold error marks the container centroids dirty, then rethrows.
    public func foldContainerCentroidSources(_ handle: EstateHandle, sourceIDs: [String],
                                             freshlyEncoded: Bool = false, now: Date) async throws {
        _ = try estate(for: handle)
        do { _ = try await updateLaneCentroids(handle, sourceIDs: sourceIDs, removing: false, rebuild: false,
                                                keyed: freshlyEncoded, now: now) }
        catch { try? await markContainerCentroidsDirty(handle, now: now); throw error }
    }
}
