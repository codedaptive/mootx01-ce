// ManagerLaneThrottle.swift
//
// The manager lane's failed-attempt throttle.

import Foundation

/// Failed-attempt throttle shared by password checks and setup codes.
///
/// The first 4 consecutive failures lock nothing. The 5th starts a 30-second lockout,
/// and each further failure (possible only once a lockout has ended) starts one twice
/// as long as the last, capped at 900 seconds: 30, 60, 120, 240, 480, 900, 900, ...
/// A success resets the count and the lockout length.
public struct ManagerLaneThrottle: Sendable, Equatable {
    /// The consecutive failure that starts the first lockout; the ones before it lock nothing.
    public static let freeFailures = 5
    /// The first lockout, in seconds.
    public static let initialLockoutSeconds: TimeInterval = 30
    /// The longest lockout, in seconds.
    public static let maxLockoutSeconds: TimeInterval = 900

    private var consecutiveFailures = 0
    private var lastLockoutSeconds: TimeInterval?
    private var lockedUntil: Date?

    public init() {}

    /// Seconds left in the current lockout, or nil when not locked.
    public func retryAfter(now: Date) -> TimeInterval? {
        guard let lockedUntil, now < lockedUntil else { return nil }
        return lockedUntil.timeIntervalSince(now)
    }

    public mutating func recordFailure(now: Date) {
        consecutiveFailures += 1
        guard consecutiveFailures >= Self.freeFailures else { return }
        let lockout = lastLockoutSeconds.map { min($0 * 2, Self.maxLockoutSeconds) } ?? Self.initialLockoutSeconds
        lastLockoutSeconds = lockout
        lockedUntil = now.addingTimeInterval(lockout)
    }

    public mutating func recordSuccess() {
        self = ManagerLaneThrottle()
    }
}
