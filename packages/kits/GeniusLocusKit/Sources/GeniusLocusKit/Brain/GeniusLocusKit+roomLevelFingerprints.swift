import Foundation
import LocusKit
import SubstrateTypes

public extension GeniusLocusKit {

    /// Returns every room-level container fingerprint (room non-empty) with
    /// its bitwise-OR aggregate over the container's active drawers, for the
    /// given estate.
    ///
    /// Forwards to `Estate.roomLevelFingerprints()`, which reads the OR
    /// aggregates the recall pruner maintains (`ContainerFingerprintStore`,
    /// spec § 11.5) straight from the `container_fingerprints` table — no
    /// drawer scan. The maintenance daemon's fingerprint-drift signal reads
    /// these as the live per-scope fingerprint and compares them against the
    /// prior snapshot's aggregates (B-1 — NeuronKit reaches the substrate only
    /// through this GLK surface).
    ///
    /// - Parameter handle: Open estate handle.
    /// - Returns: One entry per room-level container, in `wing`-ascending order.
    /// - Throws: `.estateNotOpen` if the handle is not in the registry;
    ///   underlying storage errors on SQLite failure.
    func roomLevelFingerprints(
        in handle: EstateHandle
    ) async throws -> [(wing: String, room: String, fingerprint: ContainerFingerprint)] {
        let estate = try estate(for: handle)
        return try await estate.roomLevelFingerprints()
    }
}
