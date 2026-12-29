// SynapseKitTestSupport+TappedRows.swift
//
// Shadow mutation transaction: the tapped row store and the held observer.

import Testing
import Foundation
import Synchronization
import EngramLib
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import PersistenceKitTestSupport
@testable import SynapseKit

/// A row store that sends every requirement through the tap.
struct TappedRows: RowStore {
    let backing: any RowStore
    let tap: RowTap

    func insert(table: String, values: [String: TypedValue]) async throws -> RowHandle {
        try await tap.intercept(.insert, table) { try await backing.insert(table: table, values: values) }
    }

    @discardableResult
    func upsert(table: String, values: [String: TypedValue], conflictColumns: [String]) async throws -> RowHandle {
        try await tap.intercept(.upsert, table) {
            try await backing.upsert(table: table, values: values, conflictColumns: conflictColumns)
        }
    }

    @discardableResult
    func update(table: String, values: [String: TypedValue], where predicate: StoragePredicate) async throws -> Int {
        try await tap.intercept(.update, table) {
            try await backing.update(table: table, values: values, where: predicate)
        }
    }

    func delete(table: String, where predicate: StoragePredicate) async throws -> Int {
        try await tap.intercept(.delete, table) { try await backing.delete(table: table, where: predicate) }
    }

    func query(
        table: String, where predicate: StoragePredicate?, orderBy: [OrderClause], limit: Int?, offset: Int?
    ) async throws -> [StorageRow] {
        try await tap.intercept(.query, table) {
            try await backing.query(table: table, where: predicate, orderBy: orderBy, limit: limit, offset: offset)
        }
    }

    func query(
        table: String, where predicate: StoragePredicate?, orderBy: [OrderClause], limit: Int?, offset: Int?,
        columns: [String]?
    ) async throws -> [StorageRow] {
        try await tap.intercept(.queryColumns, table) {
            try await backing.query(
                table: table, where: predicate, orderBy: orderBy, limit: limit, offset: offset, columns: columns)
        }
    }

    func querySkipCorrupt(
        table: String, where predicate: StoragePredicate?, orderBy: [OrderClause], limit: Int?, offset: Int?,
        columns: [String]?
    ) async throws -> (rows: [StorageRow], skipped: Int) {
        try await tap.intercept(.querySkipCorrupt, table) {
            try await backing.querySkipCorrupt(
                table: table, where: predicate, orderBy: orderBy, limit: limit, offset: offset, columns: columns)
        }
    }

    func count(table: String, where predicate: StoragePredicate?) async throws -> Int {
        try await tap.intercept(.count, table) { try await backing.count(table: table, where: predicate) }
    }

    func countGrouped(table: String, groupBy: GroupKey, where predicate: StoragePredicate?) async throws -> [RowGroupCount] {
        try await tap.intercept(.countGrouped, table) {
            try await backing.countGrouped(table: table, groupBy: groupBy, where: predicate)
        }
    }

    func insertSync(table: String, values: [String: TypedValue]) async throws -> RowHandle {
        try await tap.intercept(.insertSync, table) { try await backing.insertSync(table: table, values: values) }
    }

    func upsertSync(table: String, values: [String: TypedValue], conflictColumns: [String]) async throws -> RowHandle {
        try await tap.intercept(.upsertSync, table) {
            try await backing.upsertSync(table: table, values: values, conflictColumns: conflictColumns)
        }
    }

    @discardableResult
    func deleteSync(table: String, where predicate: StoragePredicate) async throws -> Int {
        try await tap.intercept(.deleteSync, table) { try await backing.deleteSync(table: table, where: predicate) }
    }
}

/// Holds vector receipts until the shared one-shot hold is released, so tests
/// can force late delivery. While a pump waits, subsequent changes remain in
/// the backend stream; one serial pump per subscription forwards them in order.
/// Other observer streams pass through unchanged.
struct HeldObserver: StorageObserver {
    let backing: any StorageObserver
    let hold: Hold

    func observe(table: String, events: Set<StorageEvent>) -> AsyncStream<TableChange> {
        let changes = backing.observe(table: table, events: events)
        guard table == "vectors" else { return changes }
        return AsyncStream { continuation in
            let pump = Task {
                for await change in changes {
                    await hold.arrive()
                    guard !Task.isCancelled else { break }
                    continuation.yield(change)
                }
                continuation.finish()
            }
            continuation.onTermination = { _ in pump.cancel() }
        }
    }

    func observeBlobs() -> AsyncStream<BlobChange> { backing.observeBlobs() }
    func observeDirtyChain() -> AsyncStream<DirtyChainEvent> { backing.observeDirtyChain() }
}
