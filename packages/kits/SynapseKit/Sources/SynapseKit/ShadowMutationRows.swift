// ShadowMutationRows.swift
//
// The RowStore a shadow mutation transaction hands its body: every call passes
// the session gate first, and writes to SynapseKit's own tables are refused.

import PersistenceKit

/// Escaped rows retain their session, so the closed gate still precedes any I/O.
final class ShadowMutationRows: RowStore {
    let owner: VectorStore
    let session: ShadowMutationSession
    let underlying: any RowStore

    init(owner: VectorStore, session: ShadowMutationSession, underlying: any RowStore) {
        self.owner = owner
        self.session = session
        self.underlying = underlying
    }

    func insert(table: String, values: [String: TypedValue]) async throws -> RowHandle {
        try session.enter(participant: false, writeTable: table)
        defer { session.exit() }
        return try await underlying.insert(table: table, values: values)
    }

    func upsert(table: String, values: [String: TypedValue], conflictColumns: [String]) async throws -> RowHandle {
        try session.enter(participant: false, writeTable: table)
        defer { session.exit() }
        return try await underlying.upsert(table: table, values: values, conflictColumns: conflictColumns)
    }

    func update(table: String, values: [String: TypedValue], where predicate: StoragePredicate) async throws -> Int {
        try session.enter(participant: false, writeTable: table)
        defer { session.exit() }
        return try await underlying.update(table: table, values: values, where: predicate)
    }

    func delete(table: String, where predicate: StoragePredicate) async throws -> Int {
        try session.enter(participant: false, writeTable: table)
        defer { session.exit() }
        return try await underlying.delete(table: table, where: predicate)
    }

    func query(table: String, where predicate: StoragePredicate?, orderBy: [OrderClause], limit: Int?, offset: Int?) async throws -> [StorageRow] {
        try session.enter(participant: false)
        defer { session.exit() }
        return try await underlying.query(table: table, where: predicate, orderBy: orderBy, limit: limit, offset: offset)
    }

    func count(table: String, where predicate: StoragePredicate?) async throws -> Int {
        try session.enter(participant: false)
        defer { session.exit() }
        return try await underlying.count(table: table, where: predicate)
    }

    func countGrouped(table: String, groupBy: GroupKey, where predicate: StoragePredicate?) async throws -> [RowGroupCount] {
        try session.enter(participant: false)
        defer { session.exit() }
        return try await underlying.countGrouped(table: table, groupBy: groupBy, where: predicate)
    }

    func query(table: String, where predicate: StoragePredicate?, orderBy: [OrderClause], limit: Int?, offset: Int?, columns: [String]?) async throws -> [StorageRow] {
        try session.enter(participant: false)
        defer { session.exit() }
        return try await underlying.query(table: table, where: predicate, orderBy: orderBy, limit: limit, offset: offset, columns: columns)
    }

    func querySkipCorrupt(table: String, where predicate: StoragePredicate?, orderBy: [OrderClause], limit: Int?, offset: Int?, columns: [String]?) async throws -> (rows: [StorageRow], skipped: Int) {
        try session.enter(participant: false)
        defer { session.exit() }
        return try await underlying.querySkipCorrupt(table: table, where: predicate, orderBy: orderBy, limit: limit, offset: offset, columns: columns)
    }

    func insertSync(table: String, values: [String: TypedValue]) async throws -> RowHandle {
        try session.enter(participant: false, writeTable: table)
        defer { session.exit() }
        return try await underlying.insertSync(table: table, values: values)
    }

    func upsertSync(table: String, values: [String: TypedValue], conflictColumns: [String]) async throws -> RowHandle {
        try session.enter(participant: false, writeTable: table)
        defer { session.exit() }
        return try await underlying.upsertSync(table: table, values: values, conflictColumns: conflictColumns)
    }

    func deleteSync(table: String, where predicate: StoragePredicate) async throws -> Int {
        try session.enter(participant: false, writeTable: table)
        defer { session.exit() }
        return try await underlying.deleteSync(table: table, where: predicate)
    }
}
