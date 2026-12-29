import CorpusKit
import Foundation
import LocusKit
import QueueKit
import SynapseKit
import SubstrateTypes

extension GeniusLocusKit {
    /// Call before destructive source/vector erasure. Matching old vectors
    /// subtract immediately; unavailable contributions mark the affected lane whole.
    /// A stale handle (closed, never opened on this kit, or mid-close) throws
    /// `GeniusLocusKitError.estateNotOpen` and marks nothing.
    public func removeContainerCentroidSources(_ handle: EstateHandle, sourceIDs: [String], now: Date) async throws {
        _ = try estate(for: handle)
        do { _ = try await updateLaneCentroids(handle, sourceIDs: sourceIDs, removing: true, rebuild: false, keyed: false, now: now) }
        catch { try? await markContainerCentroidsDirty(handle, now: now); throw error }
    }
}
