// StreamTally: counts the observer streams a storage opened and how many ended.

import Foundation
import Synchronization

/// Counts the observer streams a wrapped storage opened and how many terminated.
/// The counts sit behind a lock because the observer's termination handlers run on
/// arbitrary tasks.
final class StreamTally: Sendable {
    private struct Counts: Sendable {
        var observed = 0
        var terminated = 0
    }

    private let counts = Mutex<Counts>(Counts())

    func recordObserved() { counts.withLock { $0.observed += 1 } }
    func recordTerminated() { counts.withLock { $0.terminated += 1 } }
    var observed: Int { counts.withLock { $0.observed } }
    var terminated: Int { counts.withLock { $0.terminated } }
}
