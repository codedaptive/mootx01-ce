import Foundation
import os
import CorpusKit
import MootProductIdentity
import LocusKit
import QueueKit

public extension GeniusLocusKit {

    /// Delete recall-trace rows whose `recalledAt` is strictly before
    /// `cutoff` in the addressed estate. Returns the number of rows deleted.
    ///
    /// Queued recall-trace jobs are written first (`drainRecallTraces`), so
    /// the traces of every recall that replied before this call count.
    ///
    /// Called after the dreaming daemon reward sweep to keep the
    /// recall_trace table bounded. The cutoff must be derived from the
    /// caller's deterministic `now`.
    ///
    /// - Throws: `GeniusLocusKitError.estateNotOpen` if the handle is stale.
    @discardableResult
    func pruneRecallTraces(in handle: EstateHandle, olderThan cutoff: Date) async throws -> Int {
        let estate = try estate(for: handle)
        // Queued traces count as written: drain the recall-trace stream first.
        await drainRecallTraces(handle)
        return try await estate.pruneRecallTraces(olderThan: cutoff)
    }
}
