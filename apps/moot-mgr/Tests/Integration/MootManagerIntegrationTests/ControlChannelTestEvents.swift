// ControlChannelTestEvents.swift
//
// Waitable events, an ordered event log and a bounded poll for the
// control channel lifecycle tests.

import Testing
import Foundation
import ObserverSink
@testable import MootManager
@testable import MootManagerTestSupport

#if canImport(Glibc)
import Glibc
#else
import Darwin
#endif

/// A one-shot event that a test waits on with a deadline. `fire()` is sticky: a wait
/// that starts after the fire returns true at once. A wait that times out returns false
/// and leaves the event unfired, so a later wait can still observe it. Each waiter is
/// resumed exactly once: the fire and the deadline both remove the waiter under the lock
/// before resuming it. The deadline is a GCD timer, so the waiting test suspends and no
/// thread blocks on it.
final class BoundedEvent: @unchecked Sendable {
    private let lock = NSLock()
    private var isFired = false
    private var waiters: [UUID: CheckedContinuation<Bool, Never>] = [:]

    /// Mark the event fired and resume every current waiter with true.
    func fire() {
        let pending: [CheckedContinuation<Bool, Never>] = lock.withLock {
            isFired = true
            let all = Array(waiters.values)
            waiters.removeAll()
            return all
        }
        for continuation in pending { continuation.resume(returning: true) }
    }

    /// Wait until the event fires or `seconds` pass.
    ///
    /// - Returns: true when the event fired, false at the deadline.
    func wait(upTo seconds: Int) async -> Bool {
        await withCheckedContinuation { (continuation: CheckedContinuation<Bool, Never>) in
            let id = UUID()
            let alreadyFired: Bool = lock.withLock {
                if isFired { return true }
                waiters[id] = continuation
                return false
            }
            if alreadyFired {
                continuation.resume(returning: true)
                return
            }
            let deadline = DispatchTime.now() + DispatchTimeInterval.seconds(seconds)
            DispatchQueue.global(qos: .userInitiated).asyncAfter(deadline: deadline) {
                let expired: CheckedContinuation<Bool, Never>? = self.lock.withLock {
                    self.waiters.removeValue(forKey: id)
                }
                expired?.resume(returning: false)
            }
        }
    }
}

/// An append-only record of lifecycle events, in the order they were recorded.
final class EventOrderLog: @unchecked Sendable {
    private let lock = NSLock()
    private var names: [String] = []

    func append(_ name: String) {
        lock.withLock { names.append(name) }
    }

    var snapshot: [String] { lock.withLock { names } }
}

/// The running-flag probe that the accepted-connection hook received, handed from the accept
/// thread to the test. The hook sets it before its `parked` event fires, and the test reads it
/// only after that event, so the value is in place before the test asks for it.
final class AcceptedProbeBox: @unchecked Sendable {
    private let lock = NSLock()
    private var probe: (@Sendable () -> Bool)?

    func set(_ value: @escaping @Sendable () -> Bool) {
        lock.withLock { probe = value }
    }

    var current: (@Sendable () -> Bool)? { lock.withLock { probe } }
}

/// Poll `condition` every 5 ms until it holds or `seconds` pass, and report whether it
/// held. The lifecycle tests use this for the accept thread's `isFinished` and the
/// accepted-connection running-flag probe, which expose state without waitable events.
func pollUntil(seconds: Int, _ condition: @escaping @Sendable () -> Bool) async -> Bool {
    let clock = ContinuousClock()
    let deadline = clock.now.advanced(by: .seconds(seconds))
    while clock.now < deadline {
        if condition() { return true }
        do { try await Task.sleep(for: .milliseconds(5)) } catch { return false }
    }
    return condition()
}
