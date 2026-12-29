// RunningFlag.swift
//
// A thread-safe boolean shared between an actor and its blocking accept thread.


import Foundation

// MARK: - RunningFlag

/// A tiny thread-safe boolean shared between the actor and the blocking accept
/// thread. The accept loop runs outside actor isolation, so it needs a
/// Sendable, lock-guarded flag rather than actor-isolated state.
final class RunningFlag: @unchecked Sendable {
    private let lock = NSLock()
    private var value = false
    func set(_ v: Bool) { lock.lock(); value = v; lock.unlock() }
    func get() -> Bool { lock.lock(); defer { lock.unlock() }; return value }
}
