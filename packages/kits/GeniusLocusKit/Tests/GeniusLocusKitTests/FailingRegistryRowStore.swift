// FailingRegistryRowStore.swift
// The row store behind FailingRegistryStorage, used by EncoderLaneOffTests;
// design notes in EncoderActivationTests.swift.

import PersistenceKit

/// A row store whose `encoder_models` reads throw while its switch is
/// failing and which forwards every other call.
struct FailingRegistryRowStore: RowStore {
    let inner: any RowStore
    let failing: RegistryFailSwitch

    private func check(_ table: String) async throws {
        guard table == "encoder_models" else { return }
        await failing.gate()
        if await failing.failing {
            throw StorageError.backendUnavailable(reason: "encoder registry unreadable")
        }
    }

    func insert(table: String, values: [String: TypedValue]) async throws -> RowHandle {
        try await inner.insert(table: table, values: values)
    }
    func upsert(table: String, values: [String: TypedValue], conflictColumns: [String]) async throws -> RowHandle {
        try await inner.upsert(table: table, values: values, conflictColumns: conflictColumns)
    }
    func update(table: String, values: [String: TypedValue], where predicate: StoragePredicate) async throws -> Int {
        try await inner.update(table: table, values: values, where: predicate)
    }
    func delete(table: String, where predicate: StoragePredicate) async throws -> Int {
        try await inner.delete(table: table, where: predicate)
    }
    func query(table: String, where predicate: StoragePredicate?, orderBy: [OrderClause],
               limit: Int?, offset: Int?) async throws -> [StorageRow] {
        try await check(table)
        return try await inner.query(table: table, where: predicate, orderBy: orderBy, limit: limit, offset: offset)
    }
    func query(table: String, where predicate: StoragePredicate?, orderBy: [OrderClause],
               limit: Int?, offset: Int?, columns: [String]?) async throws -> [StorageRow] {
        try await check(table)
        return try await inner.query(table: table, where: predicate, orderBy: orderBy, limit: limit,
                                     offset: offset, columns: columns)
    }
    func count(table: String, where predicate: StoragePredicate?) async throws -> Int {
        try await inner.count(table: table, where: predicate)
    }
}
