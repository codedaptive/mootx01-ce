// SensitivityOutboundTests+Output.swift
//
// The receiving side of SensitivityOutboundTests: Output and the EventWaiter it wakes. Both read the
// file-private hang guard, so they share this file, which passes 150 lines for that reason.

import Foundation
import os
import Testing
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import SubstrateTypes
@testable import LocusKit

/// A hang guard, not the expected wait: allow for long scheduling stalls
/// in full test runs before reporting a missing event.
private let hangGuard: Duration = .seconds(120)
/// How long an absence check listens.
private let quietLimit: Duration = .milliseconds(150)

extension SensitivityOutboundTests {
    /// An event or the hang guard takes a registered id under the owner's lock;
    /// only that winner resumes the continuation, outside the lock.
    struct EventWaiter: Sendable {
        let id: UUID
        let continuation: CheckedContinuation<Bool, Never>

        /// `register` atomically checks readiness and stores the waiter if needed.
        /// Event wakes recheck readiness; they do not extend the hang guard.
        static func wait(until deadline: ContinuousClock.Instant = ContinuousClock.now + hangGuard,
                         register: (EventWaiter) -> Bool,
                         remove: @escaping @Sendable (UUID) -> EventWaiter?) async -> Bool {
            while true {
                let id = UUID()
                var guardTask: Task<Void, Never>?
                var ready = false
                let signalled = await withCheckedContinuation { continuation in
                    guard register(EventWaiter(id: id, continuation: continuation)) else {
                        ready = true
                        continuation.resume(returning: true)
                        return
                    }
                    guardTask = Task {
                        do { try await Task.sleep(until: deadline, clock: .continuous) }
                        catch { return }
                        remove(id)?.continuation.resume(returning: false)
                    }
                }
                guardTask?.cancel()
                if ready || !signalled { return signalled }
            }
        }
    }

    // MARK: - Receiving

    /// Collects one output stream; appends and finish wake event waiters with a
    /// hang guard, while absence checks observe a timed window on a live output.
    final class Output: Sendable {
        private struct State: Sendable {
            var changes: [TableChange] = []
            var taken = 0
            var finished = false
            var waiters: [UUID: EventWaiter] = [:]
        }
        private let state: OSAllocatedUnfairLock<State>
        private let pump: Task<Void, Never>

        init(_ stream: AsyncStream<TableChange>) {
            let state = OSAllocatedUnfairLock(initialState: State())
            self.state = state
            pump = Task {
                for await change in stream {
                    let waiting = state.withLock { s in
                        s.changes.append(change)
                        defer { s.waiters.removeAll() }
                        return Array(s.waiters.values)
                    }
                    for waiter in waiting { waiter.continuation.resume(returning: true) }
                }
                let waiting = state.withLock { s in
                    s.finished = true
                    defer { s.waiters.removeAll() }
                    return Array(s.waiters.values)
                }
                for waiter in waiting { waiter.continuation.resume(returning: true) }
            }
        }

        deinit { pump.cancel() }

        /// Cancels the pump and waits for its finish event; the hang guard records an issue.
        func end(_ label: String) async {
            pump.cancel()
            guard await EventWaiter.wait(register: { waiter in
                state.withLock { s in
                    if s.finished { return false }
                    s.waiters[waiter.id] = waiter
                    return true
                }
            }, remove: { [state] id in
                state.withLock { $0.waiters.removeValue(forKey: id) }
            }) else {
                Issue.record("\(label): the consumer did not end")
                return
            }
        }

        private func take() -> (change: TableChange?, finished: Bool) {
            state.withLock { s in
                guard s.taken < s.changes.count else { return (nil, s.finished) }
                s.taken += 1
                return (s.changes[s.taken - 1], false)
            }
        }

        /// Waits for the next untaken change; finished-empty or the hang guard records an issue.
        func next(_ label: String) async -> TableChange? {
            let deadline = ContinuousClock.now + hangGuard
            while await EventWaiter.wait(until: deadline, register: { waiter in
                state.withLock { s in
                    if s.taken < s.changes.count || s.finished { return false }
                    s.waiters[waiter.id] = waiter
                    return true
                }
            }, remove: { [state] id in
                state.withLock { $0.waiters.removeValue(forKey: id) }
            }) {
                let (change, finished) = take()
                if let change { return change }
                if finished { break }
            }
            Issue.record("\(label): expected a change, got none")
            return nil
        }

        /// Waits for finish and takes every remaining change; on the hang guard,
        /// records an issue for a still-open output and returns what accumulated.
        func drain(_ label: String) async -> [TableChange] {
            _ = await EventWaiter.wait(register: { waiter in
                state.withLock { s in
                    if s.finished { return false }
                    s.waiters[waiter.id] = waiter
                    return true
                }
            }, remove: { [state] id in
                state.withLock { $0.waiters.removeValue(forKey: id) }
            })
            return state.withLock { s in
                if !s.finished { Issue.record("\(label): the output did not finish after its upstream ended") }
                let rest = Array(s.changes[s.taken...])
                s.taken = s.changes.count
                return rest
            }
        }

        /// After sleeping for `quietLimit`, checks for untaken changes and that the
        /// output is still live; this does not wait on an event. A timed window
        /// allows an absence check while keeping the output live: an upstream
        /// sentinel does not order against hub-delivered retraction tombstones,
        /// and finishing and draining would end the output required live by
        /// `#expect(!finished)`. The check cannot prove nothing will arrive later.
        func quiet(_ label: String) async {
            try? await Task.sleep(for: quietLimit)
            let (extra, finished) = state.withLock { s in (Array(s.changes[s.taken...]), s.finished) }
            #expect(extra.isEmpty, "\(label): expected nothing on a live output, got \(extra)")
            #expect(!finished, "\(label): expected a live output, it finished")
        }
    }
}
