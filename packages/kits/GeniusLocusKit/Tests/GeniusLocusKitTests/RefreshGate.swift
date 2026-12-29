// RefreshGate.swift
// RefreshGate: parks the first armed audit-log read of a rebuild refresh until the test releases it.

import Testing
import Foundation
import EngramLib
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import SubstrateTypes
import GeniusLocusKitTestSupport
@testable import GeniusLocusKit
@testable import SynapseKit

/// Parks the first audit-log read after `arm()` until the test releases it or the
/// reading task is cancelled. Reads before `arm()` and after the park pass through.
///
/// The lock is held only in the synchronous helpers below, never across a suspension.
final class RefreshGate: @unchecked Sendable {
    private let lock = NSLock()
    private var armed = false
    private var released = false
    private var parked: CheckedContinuation<Void, Never>?
    private let arrivalSignal: AsyncStream<Void>.Continuation
    /// Yields once when a refresh reaches the park point.
    let arrivals: AsyncStream<Void>

    init() {
        let (stream, continuation) = AsyncStream<Void>.makeStream()
        arrivals = stream
        arrivalSignal = continuation
    }

    /// Makes the next audit-log read park.
    func arm() {
        lock.lock()
        armed = true
        lock.unlock()
    }

    /// Signals arrival, then parks the calling task. Returns at once when the gate is
    /// not armed, and returns when the park is released or the caller is cancelled.
    func parkIfArmed() async {
        guard takeArm() else { return }
        arrivalSignal.yield(())
        await withTaskCancellationHandler {
            await withCheckedContinuation { (continuation: CheckedContinuation<Void, Never>) in
                register(continuation)
            }
        } onCancel: {
            self.release()
        }
    }

    /// Ends the park. Safe to call before the reader parks, and more than once.
    func release() {
        lock.lock()
        released = true
        let continuation = parked
        parked = nil
        lock.unlock()
        continuation?.resume()
    }

    /// Suspends until a refresh reaches the park point.
    func waitForArrival() async {
        for await _ in arrivals { return }
    }

    /// Consumes the arm. Returns `true` for the one read that must park.
    private func takeArm() -> Bool {
        lock.lock()
        defer { lock.unlock() }
        guard armed else { return false }
        armed = false
        return true
    }

    /// Stores `continuation` for `release()`, or resumes it at once when the park is
    /// already over. The cancellation check covers a cancel that landed before this point.
    private func register(_ continuation: CheckedContinuation<Void, Never>) {
        lock.lock()
        if released || Task.isCancelled {
            lock.unlock()
            continuation.resume()
        } else {
            parked = continuation
            lock.unlock()
        }
    }
}
