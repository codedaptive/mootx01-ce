// NotOpenRefusalTracker.swift
//
// NotOpenRefusalTracker: PersistenceStatsSink's not-open refusal tally and log latch.

import Synchronization

/// Thread-safe tally of not-open refusals and the once-per-condition log latch.
///
/// A condition starts at the first refusal after construction or after the
/// last successful flag read, and ends at the next successful flag read.
final class NotOpenRefusalTracker: Sendable {

    /// Whether the current run of refusals has already been logged.
    private enum Condition: Sendable {
        /// No refusal since the last successful flag read (or construction).
        case clear
        /// A refusal was logged and no successful flag read has followed.
        case refusing
    }

    private struct State: Sendable {
        var refusalCount = 0
        var logCount = 0
        var condition = Condition.clear
    }

    private let state = Mutex(State())

    /// Total refusals recorded.
    var refusalCount: Int { state.withLock { $0.refusalCount } }

    /// Refusal log lines granted (one per condition).
    var logCount: Int { state.withLock { $0.logCount } }

    /// Count one refusal. Returns `true` when it starts a new condition, so
    /// the caller writes the log line; `false` while the condition is open.
    func recordRefusal() -> Bool {
        state.withLock { s in
            s.refusalCount += 1
            guard s.condition == .clear else { return false }
            s.condition = .refusing
            s.logCount += 1
            return true
        }
    }

    /// End the current condition after a successful flag read.
    func clearCondition() {
        state.withLock { $0.condition = .clear }
    }
}
