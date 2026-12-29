// RowOpProbeStorage.Gate: the gate that holds one chosen operation until the test opens it.

import Foundation
@testable import ConvergenceKitFederation
@testable import ConvergenceKit
import SubstrateTypes
import PersistenceKit

extension RowOpProbeStorage {
    /// Holds the first row operation that matches `call` until the test calls
    /// `open()`, and lets the test wait until that operation is reached. Both
    /// sides wait on a buffered stream, so the gate needs no sleep or timeout.
    /// With `anyOp`, the gate matches any operation on `call.table`; with
    /// `ready`, it holds a match only while `ready()` is true.
    final class Gate: @unchecked Sendable {
        let call: Call
        let anyOp: Bool
        let ready: @Sendable () -> Bool
        private let lock = NSLock()
        private var armed = true
        private let reached: AsyncStream<Void>
        private let reachedSignal: AsyncStream<Void>.Continuation
        private let opened: AsyncStream<Void>
        private let openSignal: AsyncStream<Void>.Continuation

        init(on call: Call, anyOp: Bool = false, when ready: @escaping @Sendable () -> Bool = { true }) {
            self.call = call
            self.anyOp = anyOp
            self.ready = ready
            (reached, reachedSignal) = AsyncStream<Void>.makeStream()
            (opened, openSignal) = AsyncStream<Void>.makeStream()
        }

        /// Suspends the first matching operation for which `ready()` is true
        /// until `open()`; nonmatches, unready calls and later matches pass at once.
        func pass(_ seen: Call) async {
            guard matches(seen), ready(), disarm() else { return }
            reachedSignal.yield(); reachedSignal.finish()
            for await _ in opened { break }
        }

        /// Returns when an operation is held or `abandonWait()` ends the stream.
        func waitUntilReached() async {
            for await _ in reached { break }
        }

        /// Ends `waitUntilReached` for a test whose operation never comes.
        func abandonWait() {
            reachedSignal.finish()
        }

        private func matches(_ seen: Call) -> Bool {
            anyOp ? seen.table == call.table : seen == call
        }

        /// Releases the held operation.
        func open() {
            openSignal.yield(); openSignal.finish()
        }

        /// True for the first caller only.
        private func disarm() -> Bool {
            lock.lock(); defer { lock.unlock() }
            let wasArmed = armed
            armed = false
            return wasArmed
        }
    }
}
