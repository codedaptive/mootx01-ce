import Foundation
import LatticeLib
import LocusKit
import PersistenceKit

public extension GeniusLocusKit {
    func applyActiveLatticeScores(_ handle: EstateHandle, requests: [LatticeApplyRequest],
                                  actorID: String, now: Date) async throws -> [LatticeApplyResult] {
        // A recall's cached fetch never outlives this write: bumped at entry and exit.
        bumpRecallGeneration(handle)
        defer { bumpRecallGeneration(handle) }
        // A stale handle throws `estateNotOpen` (after the entry bump, as
        // Rust's port does) rather than answering every request `.refused`.
        _ = try estate(for: handle)
        guard let activation = latticeScorers[handle] else { return requests.map {
            LatticeApplyResult(request: $0, disposition: .refused)
        } }
        return try await applyLatticeScores(handle, requests: requests,
            catalog: activation.catalog, policy: activation.policy, actorID: actorID, now: now)
    }
}
