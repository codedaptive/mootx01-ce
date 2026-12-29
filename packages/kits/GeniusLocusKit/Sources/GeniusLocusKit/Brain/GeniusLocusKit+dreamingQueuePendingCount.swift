
import Foundation
import MootProductIdentity
import OSLog
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitInMemory
import QueueKit
import SubstrateTypes
import LocusKit

public extension GeniusLocusKit {

    /// Non-claiming peek at the dreaming queue depth for `handle`.
    ///
    /// Returns the number of jobs pending on the `"dreaming"` stream, or `nil`
    /// if the dreaming queue has not yet been mounted for this handle.
    /// On a frozen handle the queue is transient for the handle, so a pending
    /// count or drain status of 0 says nothing about the durable backlog.
    ///
    /// Used by `AutonomicGovernor.tick` as a cheap trigger: `nil` or `0` skips
    /// the dreaming cycle entirely — no reader, estate scan or drain. Only a
    /// positive count proceeds to the full dreaming-daemon pump.
    ///
    /// Non-claiming: does NOT drain or acknowledge any jobs. A query failure
    /// (storage error) is treated as `nil` — the gate defaults to skip,
    /// which is the safe direction (no spurious wasted work).
    func dreamingQueuePendingCount(for handle: EstateHandle) async -> Int? {
        // An unmounted queue gives no count (not mounted ≠ 0).
        guard let queue = dreamingQueues[handle] else { return nil }
        // Non-claiming peek: pendingCount(stream:) does not drain or claim any job.
        return try? await queue.pendingCount(stream: StreamID(rawValue: "dreaming"))
    }
}
