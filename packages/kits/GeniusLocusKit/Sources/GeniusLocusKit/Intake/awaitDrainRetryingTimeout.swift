// awaitDrainRetryingTimeout.swift

import CorpusKit
import QueueKit

/// Waits on an encode-drain barrier, retrying each wait that ends in a drain
/// timeout.
///
/// A drain timeout is not an outage: CORPUSKIT_SPEC § 6 (`drainTimeout`, :1250)
/// says the drain may still be busy, so the caller retries the wait or keeps
/// waiting and never marks the store unavailable. A concurrent reindex can hold
/// the drain without progress for longer than one window (CORPUSKIT_SPEC
/// B-31, :1859).
///
/// `attempt` is called with `window`. The wait ends when:
/// - an attempt returns (a drained queue, or a closed estate whose barrier
///   returns early): the function returns;
/// - an attempt throws anything other than a drain timeout
///   (`CorpusKitError.drainTimeout` or `QueueError.drainTimeout`),
///   `CancellationError` included: that error is thrown at once;
/// - the task is cancelled: `CancellationError` is thrown before the next
///   attempt;
/// - `budget` is set and `elapsed()` has reached it after a drain timeout:
///   that last drain timeout is thrown unchanged, with its depths. The check
///   runs between attempts, so the wait can pass `budget` by the last
///   attempt, which outlasts `window` while the drain progresses.
///
/// A nil `budget` retries for as long as the drain times out.
/// `onTimeout` sees each drain timeout that is about to be retried.
func awaitDrainRetryingTimeout(
    window: Duration,
    budget: Duration?,
    elapsed: () -> Duration,
    attempt: (Duration) async throws -> Void,
    onTimeout: (any Error) -> Void = { _ in }
) async throws {
    while true {
        do {
            try await attempt(window)
            return
        } catch let error where isDrainTimeout(error) {
            if let budget, elapsed() >= budget { throw error }
            onTimeout(error)
        }
        try Task.checkCancellation()
    }
}

private func isDrainTimeout(_ error: any Error) -> Bool {
    switch error {
    case CorpusKitError.drainTimeout, QueueError.drainTimeout: true
    default: false
    }
}
