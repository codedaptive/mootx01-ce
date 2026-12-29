import CorpusKit
import EideticLib
import Foundation
import MootProductIdentity
import LocusKit
import OSLog
import SubstrateML

public extension GeniusLocusKit {
    /// Fold an impatient capture's freshly encoded drawer into its container
    /// centroids. The row and corpus ingest have already committed, so a fold
    /// that loses its fenced commit to a concurrent fold (the drain worker's)
    /// must not fail the capture: retry it, and after the last lost attempt
    /// leave the drawer owed a fold through the durable repair marker.
    internal func foldCapturedDrawerCentroids(_ handle: EstateHandle, drawerID: String,
        now: Date) async throws {
        for attempt in 1...Self.derivedCentroidFoldAttempts {
            do {
                try await foldContainerCentroidSources(handle, sourceIDs: [drawerID],
                    freshlyEncoded: true, now: now)
                return
            } catch is CancellationError where !Task.isCancelled {
                if attempt == Self.derivedCentroidFoldAttempts {
                    try await markContainerCentroidsDirty(handle, now: now)
                }
            }
        }
    }
}
