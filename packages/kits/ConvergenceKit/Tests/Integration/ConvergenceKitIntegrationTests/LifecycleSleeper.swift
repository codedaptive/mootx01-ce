import Synchronization

/// A poll sleep that never ends on its own: it counts entries and cancels. With `armCancelHold()`,
/// a cancelled sleep also waits for `releaseCancelHold()` before it throws.
final class LifecycleSleeper: Sendable {
    struct Counts: Sendable { var entered = 0; var cancelled = 0 }
    struct Hold: Sendable { var armed = false; var released = false; var waiter: CheckedContinuation<Void, Never>? }
    let counts = Mutex(Counts())
    let hold = Mutex(Hold())
    var snapshot: Counts { counts.withLock { $0 } }

    func sleep(_ duration: Duration) async throws {
        counts.withLock { $0.entered += 1 }
        let stream = AsyncStream<Void> { _ in }
        for await _ in stream {}
        counts.withLock { $0.cancelled += 1 }
        await withCheckedContinuation { continuation in
            let resumeNow = hold.withLock { state -> Bool in
                guard state.armed, !state.released else { return true }
                state.waiter = continuation
                return false
            }
            if resumeNow { continuation.resume() }
        }
        throw CancellationError()
    }

    func armCancelHold() {
        hold.withLock { $0.armed = true }
    }

    /// Frees a held sleep, or lets a cancel that has not reached the hold yet pass straight through.
    func releaseCancelHold() {
        hold.withLock { state in
            state.released = true
            let waiter = state.waiter
            state.waiter = nil
            return waiter
        }?.resume()
    }
}
