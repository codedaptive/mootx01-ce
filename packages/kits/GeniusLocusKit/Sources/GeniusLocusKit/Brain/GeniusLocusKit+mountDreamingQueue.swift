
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
    /// Force-mount the dreaming queue for `handle` so that `dreamingQueuePendingCount`
    /// returns a real count rather than `nil` on a fresh open.
    ///
    /// Qualifying non-frozen external recalls lazy-mount the queue through
    /// `enqueueDreamingItem`. This method mounts it eagerly so `mootx01 dream`
    /// can probe a non-frozen SQLite estate's durable backlog before any recall.
    /// A frozen handle mounts only a transient queue and never opens the sibling.
    /// Idempotent: a second call returns immediately when the queue is mounted.
    ///
    /// SQLite mount failure is logged via OSLog and falls back to an in-memory
    /// backend. If that backend cannot be opened, the queue remains unmounted.
    /// A `nil` or `0` pending count skips processing this handle's queue; it does
    /// not establish that an unopened durable backlog is empty.
    ///
    /// A handle not in the registry (closed, never opened on this kit, or
    /// mid-close) is a no-op: it returns without mounting anything, and the
    /// pending count stays `nil`.
    /// This method does not throw, so it does not report the stale handle.
    func mountDreamingQueue(for handle: EstateHandle) async {
        guard registry[handle] != nil, dreamingQueues[handle] == nil else { return }
        // Delegate to the internal lazy-mount helper. Discards the returned
        // tuple — the side effect (populating `dreamingQueues[handle]`) is what
        // we need. SQLite errors fall back inside `ensureDreamingQueue`; any
        // in-memory schema error is ignored here and leaves the queue unmounted.
        _ = try? await ensureDreamingQueue(for: handle)
    }
}
