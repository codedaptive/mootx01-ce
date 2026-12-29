// ForeignWriteGateTaskFixtures.swift
// ForeignWriteGateTests setup: the signal, actor-hop writer, injected failure and task box.

import Testing
import Foundation
import SubstrateTypes
import PersistenceKit
@testable import PersistenceKitSQLite
@testable import PersistenceKitInMemory
import PersistenceKitTestSupport

/// One-shot signal a test task can wait on and other tasks can poll.
/// Each wait fails after 30 s: longer than queue formation's 10 s, below the suite limit.
actor Signal {
    private var fired = false
    private var waiters: [UUID: (continuation: CheckedContinuation<Void, Never>, deadline: Task<Void, Never>)] = [:]
    func fire() {
        fired = true
        let waiting = waiters
        waiters.removeAll()
        for waiter in waiting.values {
            waiter.deadline.cancel()
            waiter.continuation.resume()
        }
    }
    func wait() async {
        if fired { return }
        let id = UUID()
        await withCheckedContinuation { continuation in
            let deadline = Task {
                do { try await Task.sleep(for: .seconds(30)) }
                catch { return }
                expire(id)
            }
            waiters[id] = (continuation, deadline)
        }
    }
    private func expire(_ id: UUID) {
        // Removal is actor-isolated with fire(), so only one path can resume a waiter.
        guard let waiter = waiters.removeValue(forKey: id) else { return }
        Issue.record("Signal.wait() timed out after 30 s without fire()")
        waiter.continuation.resume()
    }
    var isFired: Bool { fired }
}

/// Writes through a storage handle from inside another actor, so a
/// transaction body can reach a write by an actor hop rather than directly.
actor HopWriter {
    func insert(_ storage: any Storage, id: UUID, val: String) async throws {
        _ = try await storage.rowStore.insert(table: "items", values: [
            "id": .uuid(id), "val": .text(val)])
    }
}

struct InjectedFailure: Error {}

/// Holds an unstructured task so a test can await it later.
actor TaskBox {
    private var task: Task<Void, any Error>?
    func set(_ task: Task<Void, any Error>) { self.task = task }
    func value() async throws { try await task?.value }
}
