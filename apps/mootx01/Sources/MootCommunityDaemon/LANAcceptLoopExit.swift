// LANAcceptLoopExit.swift
// One-shot, awaitable signal that the LAN accept thread has exited.

import Synchronization

/// One-shot signal that the accept thread has exited, awaitable without
/// blocking a cooperative-pool thread.
///
/// Both `stop()` and a concurrent `start()` wait on it, so it holds any number
/// of waiters. The thread may exit before a waiter arrives (the wake byte ends
/// its poll() at once), so the latch records `done` and a later `wait()` returns
/// at once; a `wait()` that arrives first parks its continuation for `signal()`
/// to resume. Either way each continuation is resumed exactly once.
final class LANAcceptLoopExit: Sendable {
    private let state = Mutex<(done: Bool, waiters: [CheckedContinuation<Void, Never>])>((false, []))

    /// Marks the loop exited and resumes every parked waiter. Called from the
    /// accept thread's `defer`.
    func signal() {
        let waiters = state.withLock { state in
            state.done = true
            defer { state.waiters = [] }
            return state.waiters
        }
        waiters.forEach { $0.resume() }
    }

    /// Suspends until `signal()` has run.
    func wait() async {
        await withCheckedContinuation { (continuation: CheckedContinuation<Void, Never>) in
            let alreadyDone = state.withLock { state in
                if !state.done { state.waiters.append(continuation) }
                return state.done
            }
            if alreadyDone { continuation.resume() }
        }
    }
}
