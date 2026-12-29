import Foundation
import LatticeLib
import LocusKit
import PersistenceKit

public extension GeniusLocusKit {
    func reviewActiveLatticeScores(_ handle: EstateHandle, sourceIDs: [String]) async throws -> [LatticeSuggestion] {
        // A stale handle throws `estateNotOpen` rather than answering `[]`.
        _ = try estate(for: handle)
        guard let activation = latticeScorers[handle] else { return [] }
        return try await reviewLatticeScores(handle, sourceIDs: sourceIDs,
            catalog: activation.catalog, policy: activation.policy)
    }
}
