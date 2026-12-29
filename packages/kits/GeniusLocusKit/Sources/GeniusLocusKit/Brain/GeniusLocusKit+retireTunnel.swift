import Foundation
import os
import CorpusKit
import MootProductIdentity
import LocusKit
import QueueKit

public extension GeniusLocusKit {

    /// Retire a tunnel by flipping bit 13 of its `operationalBitmap`.
    ///
    /// Called by OMEGA through the GLK seam (B-1: NeuronKit reaches the substrate
    /// only through GLK verb surface, never directly). Delegates to
    /// `Estate.retireTunnel(id:changedBy:now:)`.
    ///
    /// - Throws: `GeniusLocusKitError.estateNotOpen` if the handle is stale;
    ///   `LocusKitError.tunnelNotFound` if no non-tombstoned tunnel with `tunnelId` exists.
    func retireTunnel(
        in handle: EstateHandle,
        id tunnelId: String,
        changedBy: String,
        now: Date
    ) async throws {
        let estate = try estate(for: handle)
        try await estate.retireTunnel(id: tunnelId, changedBy: changedBy, now: now)
    }
}
