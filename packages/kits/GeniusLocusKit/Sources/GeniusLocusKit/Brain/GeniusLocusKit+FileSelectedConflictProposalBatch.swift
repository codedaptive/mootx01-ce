import Foundation
import LocusKit

public extension GeniusLocusKit {
    /// File selected candidates in input order inside one serializable
    /// LocusKit transaction: all or nothing. The first stale selection rolls
    /// back the whole batch and is named by index and drawers. A duplicate pair
    /// later in the batch answers `existing` with the tunnel an earlier
    /// selection created (the transaction reads its own writes). Storage faults
    /// throw. Created edges carry the caller's `now`; empty input files nothing.
    /// This is the only filing entry for selections, separate from the all-candidate
    /// sweep `proposeConflictTunnels`, whose cached state is not safe for ARIA replay.
    func fileSelectedConflictProposalBatch(
        _ proposals: [SelectedConflictProposal],
        in handle: EstateHandle,
        now: Date
    ) async throws -> ConflictProposalBatchOutcome {
        let estate = try estate(for: handle)
        switch try await estate.fileAtomicConflictProposals(proposals.map(\.atomicRequest), now: now) {
        case .filed(let outcomes):
            return .filed(outcomes)
        case .stale(let index):
            return .stale(
                index: index,
                sourceDrawerID: proposals[index].sourceDrawerID,
                targetDrawerID: proposals[index].targetDrawerID)
        }
    }
}
