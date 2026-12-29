// CallRecordingRowStore.swift
// The forwarding RowStore a CallRecordingStorage hands out, for EstateFormatRequireCurrentTests.

import Foundation
import Testing
@testable import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitSQLite
import SQLite3
import GeniusLocusKitTestSupport

/// The row store a `CallRecordingStorage` hands out. Reads are permitted; every
/// write, sync-tagged write, and any other call is recorded as not permitted.
final class CallRecordingRowStore: RowStore, @unchecked Sendable {
    private let inner: any RowStore
    private let log: StorageCallLog

    init(inner: any RowStore, log: StorageCallLog) {
        self.inner = inner
        self.log = log
    }

    func insert(table: String, values: [String: TypedValue]) async throws -> RowHandle {
        log.record("rowStore.insert(\(table))", permitted: false)
        return try await inner.insert(table: table, values: values)
    }

    func upsert(
        table: String,
        values: [String: TypedValue],
        conflictColumns: [String]
    ) async throws -> RowHandle {
        log.record("rowStore.upsert(\(table))", permitted: false)
        return try await inner.upsert(table: table, values: values, conflictColumns: conflictColumns)
    }

    @discardableResult
    func update(
        table: String,
        values: [String: TypedValue],
        where predicate: StoragePredicate
    ) async throws -> Int {
        log.record("rowStore.update(\(table))", permitted: false)
        return try await inner.update(table: table, values: values, where: predicate)
    }

    @discardableResult
    func delete(table: String, where predicate: StoragePredicate) async throws -> Int {
        log.record("rowStore.delete(\(table))", permitted: false)
        return try await inner.delete(table: table, where: predicate)
    }

    func query(
        table: String,
        where predicate: StoragePredicate?,
        orderBy: [OrderClause],
        limit: Int?,
        offset: Int?
    ) async throws -> [StorageRow] {
        log.record("rowStore.query(\(table))", permitted: true)
        return try await inner.query(
            table: table, where: predicate, orderBy: orderBy, limit: limit, offset: offset)
    }

    func query(
        table: String,
        where predicate: StoragePredicate?,
        orderBy: [OrderClause],
        limit: Int?,
        offset: Int?,
        columns: [String]?
    ) async throws -> [StorageRow] {
        log.record("rowStore.query(\(table))", permitted: true)
        return try await inner.query(
            table: table, where: predicate, orderBy: orderBy, limit: limit, offset: offset,
            columns: columns)
    }

    func querySkipCorrupt(
        table: String,
        where predicate: StoragePredicate?,
        orderBy: [OrderClause],
        limit: Int?,
        offset: Int?,
        columns: [String]?
    ) async throws -> (rows: [StorageRow], skipped: Int) {
        log.record("rowStore.querySkipCorrupt(\(table))", permitted: true)
        return try await inner.querySkipCorrupt(
            table: table, where: predicate, orderBy: orderBy, limit: limit, offset: offset,
            columns: columns)
    }

    func count(table: String, where predicate: StoragePredicate?) async throws -> Int {
        log.record("rowStore.count(\(table))", permitted: true)
        return try await inner.count(table: table, where: predicate)
    }

    func insertSync(table: String, values: [String: TypedValue]) async throws -> RowHandle {
        log.record("rowStore.insertSync(\(table))", permitted: false)
        return try await inner.insertSync(table: table, values: values)
    }

    func upsertSync(
        table: String,
        values: [String: TypedValue],
        conflictColumns: [String]
    ) async throws -> RowHandle {
        log.record("rowStore.upsertSync(\(table))", permitted: false)
        return try await inner.upsertSync(table: table, values: values, conflictColumns: conflictColumns)
    }

    @discardableResult
    func deleteSync(table: String, where predicate: StoragePredicate) async throws -> Int {
        log.record("rowStore.deleteSync(\(table))", permitted: false)
        return try await inner.deleteSync(table: table, where: predicate)
    }
}
