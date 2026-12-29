// EstateHostWorkerLedger.swift
import Synchronization

/// Counts the worker loops of one host that have started and not yet ended.
///
/// The count is raised by the host BEFORE the worker Task is created, so a
/// reader that runs right after `start()` already sees every launched worker,
/// whether or not the Task has been scheduled yet. The worker lowers it as its
/// last act.
final class EstateHostWorkerLedger: Sendable {
    private let live = Mutex(0)

    /// Workers launched and not yet ended.
    var liveCount: Int {
        live.withLock { $0 }
    }

    /// Records one launched worker.
    func began() {
        live.withLock { $0 += 1 }
    }

    /// Records one worker whose loop has ended.
    func ended() {
        live.withLock { $0 -= 1 }
    }
}
