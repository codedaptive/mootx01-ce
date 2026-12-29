// CacheInvalidator+Consumption.swift
//
// The actor that counts consumed changes and parks the waiters of
// `waitForConsumedChanges`.

import Foundation

extension CacheInvalidator {
    /// Records completion after cache eviction, not merely stream delivery. Keeping
    /// the count and waiter registration on one actor prevents a missed wake-up.
    ///
    /// Each parked waiter has an id. Every way a waiter ends (target reached,
    /// observation finished, timeout, task cancellation) goes through
    /// `resolve(_:returning:)`, which removes the id from `waiters` and resumes the
    /// continuation only if the id was still present. So a continuation is resumed
    /// exactly once, and a timeout or cancellation that arrives after the waiter
    /// already ended finds nothing and does nothing.
    actor Consumption {
        private struct Waiter {
            let target: Int
            let continuation: CheckedContinuation<Bool, Never>
            /// Sleeps for the wait's timeout, then expires the waiter. Cancelled
            /// when the waiter ends another way, so it holds nothing past the wait.
            let timer: Task<Void, Never>
        }

        private var count = 0
        private var finished = false
        private var nextWaiterID = 0
        private var waiters: [Int: Waiter] = [:]

        var parkedWaiterCount: Int { waiters.count }

        func wait(for target: Int, timeout: Duration) async -> Bool {
            let id = nextWaiterID
            nextWaiterID += 1
            return await withTaskCancellationHandler {
                await withCheckedContinuation { continuation in
                    // This body runs synchronously on the actor, so `record`,
                    // `finish` and `expire` cannot interleave with it. The checks
                    // and the registration are one step: a change consumed or a
                    // cancellation raised before this point is seen here, and one
                    // raised after it finds the registered waiter.
                    if count >= target {
                        continuation.resume(returning: true)
                    } else if finished || Task.isCancelled {
                        continuation.resume(returning: false)
                    } else {
                        waiters[id] = Waiter(
                            target: target,
                            continuation: continuation,
                            timer: expiry(of: id, after: timeout)
                        )
                    }
                }
            } onCancel: {
                // onCancel is synchronous and may run on any thread, so it hops
                // to the actor. If the waiter is not registered yet, the
                // `Task.isCancelled` check above ends it instead.
                Task { await self.expire(id) }
            }
        }

        func record() {
            count += 1
            let ready = waiters.filter { $0.value.target <= count }.map(\.key)
            for id in ready { resolve(id, returning: true) }
        }

        func finish() {
            finished = true
            for id in Array(waiters.keys) { resolve(id, returning: false) }
        }

        /// Ends waiter `id` with false if it is still parked (timeout or cancellation).
        func expire(_ id: Int) {
            resolve(id, returning: false)
        }

        private func resolve(_ id: Int, returning result: Bool) {
            guard let waiter = waiters.removeValue(forKey: id) else { return }
            waiter.timer.cancel()
            waiter.continuation.resume(returning: result)
        }

        /// The timer for waiter `id`. Nonisolated so the task does not run on the
        /// actor while it sleeps; `Task.sleep` measures on the continuous clock.
        private nonisolated func expiry(of id: Int, after timeout: Duration) -> Task<Void, Never> {
            Task {
                do {
                    try await Task.sleep(for: timeout)
                } catch {
                    return
                }
                await self.expire(id)
            }
        }
    }
}
