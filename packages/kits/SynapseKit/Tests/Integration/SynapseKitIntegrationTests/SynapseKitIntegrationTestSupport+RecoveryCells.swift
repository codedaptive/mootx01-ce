// SynapseKitIntegrationTestSupport+RecoveryCells.swift
//
// Shared resident recovery: the install receipts, the recovery latch and the slot.

import Testing
import Foundation
import Synchronization
import EngramLib
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import PersistenceKitTestSupport
import PersistenceKitPostgreSQL
import PersistenceKitPostgreSQLTestSupport
@testable import SynapseKit

/// A completion receipt from the actual resident install, not from stream
/// scheduling. The lock covers registration racing the install callback.
final class InstallReceipts: @unchecked Sendable {
    private let lock = NSLock()
    private var installed: Set<RowKey> = []
    private var waiters: [RowKey: [UUID: CheckedContinuation<Void, Never>]] = [:]

    func accept(_ changes: [TableChange]) {
        let ready = lock.withLock { () -> [CheckedContinuation<Void, Never>] in
            var ready: [CheckedContinuation<Void, Never>] = []
            for key in changes.compactMap(\.rowKey) {
                installed.insert(key)
                ready.append(contentsOf: (waiters.removeValue(forKey: key) ?? [:]).values)
            }
            return ready
        }
        for waiter in ready { waiter.resume() }
    }

    func wait(for key: RowKey) async {
        let ticket = UUID()
        await withTaskCancellationHandler {
            await withCheckedContinuation { continuation in
                let resumeNow = lock.withLock {
                    if installed.contains(key) || Task.isCancelled { return true }
                    waiters[key, default: [:]][ticket] = continuation
                    return false
                }
                if resumeNow { continuation.resume() }
            }
        } onCancel: {
            let waiter = lock.withLock { waiters[key]?.removeValue(forKey: ticket) }
            waiter?.resume()
        }
    }
}

/// A one-way signal, readable as a flag or awaited without blocking a thread.
final class RecoveryLatch: @unchecked Sendable {
    private let lock = NSLock()
    private var raised = false
    private var waiters: [CheckedContinuation<Void, Never>] = []

    func raise() {
        let ready = lock.withLock {
            raised = true
            let ready = waiters
            waiters = []
            return ready
        }
        for waiter in ready { waiter.resume() }
    }

    var isRaised: Bool {
        lock.withLock { raised }
    }

    func wait() async {
        await withCheckedContinuation { continuation in
            let completed = lock.withLock {
                if raised { return true }
                waiters.append(continuation)
                return false
            }
            if completed { continuation.resume() }
        }
    }
}

/// A one-value cell set from a hook and read by the test.
final class Slot<Value: Sendable>: @unchecked Sendable {
    private let lock = NSLock()
    private var value: Value?

    func put(_ newValue: Value) {
        lock.withLock { value = newValue }
    }

    func get() -> Value? {
        lock.withLock { value }
    }
}
