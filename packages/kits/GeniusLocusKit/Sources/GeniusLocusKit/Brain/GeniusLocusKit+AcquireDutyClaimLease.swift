// Taking a duty stream's claim lease (DutyClaimLease.swift) through the
// queue checkpoint store.

import QueueKit

extension GeniusLocusKit {
    /// Ask for `kind`'s claim lease on `handle`'s duty queue.
    func acquireDutyClaimLease(_ kind: DutyKind, in handle: EstateHandle) async -> DutyClaimLease {
        do {
            guard let lease = try await factCheckpoints(handle).acquireDrainLease(stream: kind.claimLeaseStream) else {
                return .heldByOther
            }
            return .held(lease)
        } catch {
            return .unavailable(String(describing: error))
        }
    }
}
