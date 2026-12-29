// SynapseKitTestSupport+RowTap.swift
//
// Shadow mutation transaction: the row-call log and its one-shot hooks.

import Testing
import Foundation
import Synchronization
import EngramLib
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import PersistenceKitTestSupport
@testable import SynapseKit

// MARK: - Row tap

enum RowOp: Sendable, Equatable {
    case insert, upsert, update, delete, insertSync, upsertSync, deleteSync
    case query, queryColumns, querySkipCorrupt, count, countGrouped

    var isWrite: Bool {
        switch self {
        case .insert, .upsert, .update, .delete, .insertSync, .upsertSync, .deleteSync: true
        case .query, .queryColumns, .querySkipCorrupt, .count, .countGrouped: false
        }
    }
}

enum OpClass: Sendable { case read, write }

struct RowCall: Sendable {
    let op: RowOp
    let table: String
}

/// Logs every row call that reaches storage, and runs one-shot hooks and
/// faults on the first call of a class to a table.
final class RowTap: Sendable {
    private struct Hook: Sendable {
        let kind: OpClass
        let table: String
        let after: Bool
        let run: @Sendable () async -> Void
    }

    private struct Fault: Sendable {
        let kind: OpClass
        let table: String
        let error: StorageError
    }

    private struct State: Sendable {
        var calls: [RowCall] = []
        var hooks: [Hook] = []
        var faults: [Fault] = []
    }

    private let state = Mutex(State())

    /// Run `hook` once, inside the next `kind` call to `table`: before the
    /// call reaches storage, or after it returns when `after` is set.
    func on(_ kind: OpClass, _ table: String, after: Bool = false, _ hook: @escaping @Sendable () async -> Void) {
        state.withLock { $0.hooks.append(Hook(kind: kind, table: table, after: after, run: hook)) }
    }

    /// Fail the next `kind` call to `table` with `error`, before storage.
    func failNext(_ kind: OpClass, _ table: String, with error: StorageError) {
        state.withLock { $0.faults.append(Fault(kind: kind, table: table, error: error)) }
    }

    var count: Int { state.withLock { $0.calls.count } }

    func calls(_ op: RowOp, table: String) -> Int {
        state.withLock { $0.calls.filter { $0.op == op && $0.table == table }.count }
    }

    func writes(to table: String? = nil) -> Int {
        state.withLock { s in s.calls.filter { $0.op.isWrite && (table == nil || $0.table == table) }.count }
    }

    func intercept<R>(_ op: RowOp, _ table: String, _ call: () async throws -> R) async throws -> R {
        let kind: OpClass = op.isWrite ? .write : .read
        let (hooks, fault) = state.withLock { s -> ([Hook], StorageError?) in
            s.calls.append(RowCall(op: op, table: table))
            let matching = s.hooks.filter { $0.kind == kind && $0.table == table }
            s.hooks.removeAll { $0.kind == kind && $0.table == table }
            guard let index = s.faults.firstIndex(where: { $0.kind == kind && $0.table == table }) else {
                return (matching, nil)
            }
            return (matching, s.faults.remove(at: index).error)
        }
        if let fault { throw fault }
        for hook in hooks where !hook.after { await hook.run() }
        let result = try await call()
        for hook in hooks where hook.after { await hook.run() }
        return result
    }
}
