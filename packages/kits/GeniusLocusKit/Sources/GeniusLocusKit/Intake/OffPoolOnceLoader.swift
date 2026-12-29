import Foundation

/// Runs a blocking one-time load on a dedicated Dispatch queue and lets async
/// callers await its completion without blocking a cooperative-pool thread.
///
/// The load runs exactly once per instance. The first `ensureLoaded()` call
/// starts it; calls that arrive while it runs suspend until it ends; calls
/// after it ended return at once.
///
/// `@unchecked Sendable`: every mutable field is guarded by `lock`.
final class OffPoolOnceLoader: @unchecked Sendable {

    /// Load progress. `loading` holds the continuations of the callers that
    /// arrived while the load ran; they are resumed when it ends.
    private enum State {
        case idle
        case loading([CheckedContinuation<Void, Never>])
        case loaded
    }

    private let lock = NSLock()
    private var state: State = .idle
    private let load: @Sendable () -> Void
    private let queue: DispatchQueue

    /// - Parameters:
    ///   - label: The Dispatch queue label the load runs on.
    ///   - load: The blocking work. It runs once, on the dedicated queue,
    ///     never on the caller's thread.
    init(label: String, load: @escaping @Sendable () -> Void) {
        self.load = load
        // userInitiated: callers are waiting on the result to admit an estate.
        self.queue = DispatchQueue(label: label, qos: .userInitiated)
    }

    /// True once the load has finished.
    var isLoaded: Bool {
        lock.withLock {
            if case .loaded = state { return true }
            return false
        }
    }

    /// Return once the load has finished, starting it on the first call.
    /// Suspends the caller while the load runs; never blocks its thread.
    func ensureLoaded() async {
        if isLoaded { return }
        await withCheckedContinuation { (continuation: CheckedContinuation<Void, Never>) in
            let start: Bool = lock.withLock {
                switch state {
                case .loaded:
                    continuation.resume()
                    return false
                case .loading(var waiters):
                    waiters.append(continuation)
                    state = .loading(waiters)
                    return false
                case .idle:
                    state = .loading([continuation])
                    return true
                }
            }
            guard start else { return }
            queue.async { [self] in
                load()
                finish()
            }
        }
    }

    /// Mark the load finished and resume every waiting caller. The waiters are
    /// resumed outside the lock so a resumed caller can re-enter at once.
    private func finish() {
        let waiters: [CheckedContinuation<Void, Never>] = lock.withLock {
            guard case .loading(let waiting) = state else { return [] }
            state = .loaded
            return waiting
        }
        for waiter in waiters { waiter.resume() }
    }
}
