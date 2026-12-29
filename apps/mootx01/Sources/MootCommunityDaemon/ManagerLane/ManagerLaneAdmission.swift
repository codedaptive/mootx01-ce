// ManagerLaneAdmission.swift
//
// The listener's admission count: the connections being served, up to a limit.

import Synchronization

/// Counts the connections being served, up to a limit.
final class ManagerLaneAdmission: Sendable {
    private let limit: Int
    private let inFlight = Mutex(0)

    init(limit: Int) {
        self.limit = limit
    }

    /// Takes a slot and returns true, or returns false when all `limit` are taken.
    func admit() -> Bool {
        inFlight.withLock { count in
            guard count < limit else { return false }
            count += 1
            return true
        }
    }

    /// Frees a slot taken by `admit()`.
    func release() {
        inFlight.withLock { $0 -= 1 }
    }
}
