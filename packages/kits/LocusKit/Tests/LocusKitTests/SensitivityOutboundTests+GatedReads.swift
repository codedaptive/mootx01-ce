// SensitivityOutboundTests+GatedReads.swift
//
// A row store for SensitivityOutboundTests that holds keyed reads until the test opens the gate.

import Foundation
import os
import Testing
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import SubstrateTypes
@testable import LocusKit

extension SensitivityOutboundTests {
    /// A row store whose queries with a non-nil predicate wait, ignoring cancellation,
    /// until the test opens the gate; queries without a predicate and counts pass.
    /// This holds the observer's values-less update read but not the retraction scan.
    /// Writes are refused.
    final class GatedReads: RowStore {
        private struct State: Sendable {
            var entered = false
            var open = false
            var waiting: [CheckedContinuation<Void, Never>] = []
            var enteredWaiters: [UUID: EventWaiter] = [:]
        }
        private let base: any RowStore
        private let state = OSAllocatedUnfairLock(initialState: State())
        private static let refused = StorageError.featureGated(feature: "GatedReads writes")

        init(base: any RowStore) { self.base = base }

        /// Waits for a keyed read's entry event; the hang guard records an issue.
        func entered(_ label: String) async {
            guard await EventWaiter.wait(register: { waiter in
                state.withLock { s in
                    if s.entered { return false }
                    s.enteredWaiters[waiter.id] = waiter
                    return true
                }
            }, remove: { [state] id in
                state.withLock { $0.enteredWaiters.removeValue(forKey: id) }
            }) else {
                Issue.record("\(label): no keyed read began")
                return
            }
        }

        /// Releases every held keyed read and lets later ones pass.
        func open() {
            let held = state.withLock { s in
                s.open = true
                defer { s.waiting.removeAll() }
                return s.waiting
            }
            for read in held { read.resume() }
        }

        func insert(table: String, values: [String: TypedValue]) async throws -> RowHandle { throw Self.refused }
        func upsert(table: String, values: [String: TypedValue], conflictColumns: [String]) async throws -> RowHandle {
            throw Self.refused
        }
        func update(table: String, values: [String: TypedValue], where predicate: StoragePredicate) async throws -> Int {
            throw Self.refused
        }
        func delete(table: String, where predicate: StoragePredicate) async throws -> Int { throw Self.refused }
        func query(table: String, where predicate: StoragePredicate?, orderBy: [OrderClause],
                   limit: Int?, offset: Int?) async throws -> [StorageRow] {
            if predicate != nil {
                await withCheckedContinuation { read in
                    let (passes, enteredWaiters) = state.withLock { s in
                        s.entered = true
                        defer { s.enteredWaiters.removeAll() }
                        if !s.open { s.waiting.append(read) }
                        return (s.open, Array(s.enteredWaiters.values))
                    }
                    for waiter in enteredWaiters { waiter.continuation.resume(returning: true) }
                    if passes { read.resume() }
                }
            }
            return try await base.query(table: table, where: predicate, orderBy: orderBy, limit: limit, offset: offset)
        }
        func count(table: String, where predicate: StoragePredicate?) async throws -> Int {
            try await base.count(table: table, where: predicate)
        }
    }
}
