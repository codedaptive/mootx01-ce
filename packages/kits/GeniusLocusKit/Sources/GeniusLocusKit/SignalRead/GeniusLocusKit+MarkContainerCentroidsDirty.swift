import Foundation
import QueueKit
import SubstrateTypes

extension GeniusLocusKit {
    /// Durable dirty token owned by the span duty. Every source
    /// change replaces the token, so a concurrent rebuild cannot clear newer
    /// debt. Absence means the estate has never built container centroids.
    ///
    /// A lost compare-and-swap is read again. Only a settle (over a non-clean
    /// token) and `noteContainerCentroidsBornEmpty` (over none) write "clean",
    /// so any other token newer than our read was written after our caller's
    /// commit and already makes the estate owed: the call returns. A clean
    /// token means a settle ran in between, so the marker tries again, up to
    /// four attempts, and throws if every one meets a clean token.
    ///
    /// A close, or a close and reopen, during one of its awaits throws
    /// `estateNotOpen` before the next write: the checkpoints it holds belong
    /// to an open that is gone.
    func markContainerCentroidsDirty(_ handle: EstateHandle, now: Date) async throws {
        let openGeneration = derivedRebuildGenerations[handle] // read before any await
        let checkpoints = try await factCheckpoints(handle)
        let stamp = HLC(physicalTime: EpochMillis.from(now),
                        logicalCount: 0, nodeID: 0)
        for _ in 0..<4 {
            let old = try await checkpoints.read(id: Self.centroidRefreshID,
                                                 stream: Self.centroidRefreshStream)
            guard isStillOpen(handle, since: openGeneration) else {
                throw GeniusLocusKitError.estateNotOpen(estateUUID: handle.estateUUID)
            }
            try await writeCentroidDirtyMarkerRival(checkpoints, expected: old, stamp: stamp)
            guard isStillOpen(handle, since: openGeneration) else {
                throw GeniusLocusKitError.estateNotOpen(estateUUID: handle.estateUUID)
            }
            let token = Data("dirty:\(UUID().uuidString)".utf8)
            if try await checkpoints.compareAndSwap(id: Self.centroidRefreshID,
                stream: Self.centroidRefreshStream, expected: old, payload: token,
                stamp: stamp) { return }
            guard try await checkpoints.read(id: Self.centroidRefreshID,
                stream: Self.centroidRefreshStream) == Data("clean".utf8) else { return }
        }
        throw GeniusLocusKitError.underlyingEstateFailure(reason: "centroid dirty marker raced")
    }

    /// Queue rivals for the dirty marker (test seam): each marker attempt takes
    /// the first one and writes it to the refresh checkpoint after the marker
    /// reads it and before the marker's own compare-and-swap, so that swap
    /// loses exactly as it does to a concurrent writer.
    internal func forceCentroidDirtyMarkerRivalsForTests(_ rivals: [CentroidDirtyMarkerRival]) {
        centroidDirtyMarkerRivalsForTests = rivals
    }

    /// Writes the next queued rival over `expected`; does nothing when none is queued.
    private func writeCentroidDirtyMarkerRival(_ checkpoints: QueueCheckpointStore,
                                               expected: Data?, stamp: HLC) async throws {
        guard !centroidDirtyMarkerRivalsForTests.isEmpty else { return }
        let payload: Data
        switch centroidDirtyMarkerRivalsForTests.removeFirst() {
        case .dirty: payload = Data("dirty:\(UUID().uuidString)".utf8)
        case .clean: payload = Data("clean".utf8)
        }
        _ = try await checkpoints.compareAndSwap(id: Self.centroidRefreshID,
            stream: Self.centroidRefreshStream, expected: expected, payload: payload,
            stamp: stamp)
    }
}
