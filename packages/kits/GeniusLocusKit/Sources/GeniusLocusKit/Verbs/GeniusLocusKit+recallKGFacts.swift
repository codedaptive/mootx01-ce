import Foundation
import LocusKit

public extension GeniusLocusKit {
    /// Recall all active kg-fact rows from the estate addressed by `handle`.
    ///
    /// Returns the kg-facts whose typed state is in declared Cluster A —
    /// active, pending, contested or accepted —
    /// ordered by `filedAt` ascending. Delegates to `Estate.allKGFacts`.
    ///
    /// Holds the kit's `foregroundGate` for the whole call, so duty drains yield to it; for client calls.
    /// Background work calls `recallKGFactsBackground(_:)`.
    ///
    /// - Throws: `GeniusLocusKitError.estateNotOpen` if `handle` is stale.
    func recallKGFacts(_ handle: EstateHandle) async throws -> [KGFact] {
        foregroundGate.enter()
        defer { foregroundGate.leave() }
        return try await recallKGFactsBackground(handle)
    }
}
