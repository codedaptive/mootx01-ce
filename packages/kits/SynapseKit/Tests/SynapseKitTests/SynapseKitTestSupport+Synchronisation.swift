// SynapseKitTestSupport+Synchronisation.swift
//
// Shadow mutation transaction: the shared cell, latch and hold.

import Testing
import Foundation
import Synchronization
import EngramLib
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import PersistenceKitTestSupport
@testable import SynapseKit

// MARK: - Synchronisation

/// A value shared between the test, a session body and storage hooks.
final class Cell<Value: Sendable>: Sendable {
    private let state: Mutex<Value>
    init(_ value: Value) { state = Mutex(value) }
    var value: Value {
        get { state.withLock { $0 } }
        set { state.withLock { $0 = newValue } }
    }
}

/// Opens once; every waiter, earlier or later, then proceeds.
final class Latch: Sendable {
    private let state = Mutex<(open: Bool, waiters: [CheckedContinuation<Void, Never>])>((false, []))

    func open() {
        let waiters = state.withLock { s -> [CheckedContinuation<Void, Never>] in
            s.open = true
            let waiting = s.waiters
            s.waiters = []
            return waiting
        }
        for waiter in waiters { waiter.resume() }
    }

    func wait() async {
        await withCheckedContinuation { (continuation: CheckedContinuation<Void, Never>) in
            let ready = state.withLock { s -> Bool in
                if s.open { return true }
                s.waiters.append(continuation)
                return false
            }
            if ready { continuation.resume() }
        }
    }
}

/// Holds whoever arrives until `release()`. `reached` opens on arrival.
final class Hold: Sendable {
    let reached = Latch()
    private let released = Latch()
    private let arrived = Mutex(false)

    var fired: Bool { arrived.withLock { $0 } }

    func arrive() async {
        arrived.withLock { $0 = true }
        reached.open()
        await released.wait()
    }

    func release() { released.open() }
}
