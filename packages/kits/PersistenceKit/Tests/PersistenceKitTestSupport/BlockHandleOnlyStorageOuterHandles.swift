// BlockHandleOnlyStorageOuterHandles.swift

import Foundation
import PersistenceKit

// MARK: - Outer handles

struct OuterRows: RowStore {
    let inner: any RowStore
    let owner: BlockHandleOnlyStorage

    func insert(table: String, values: [String: TypedValue]) async throws -> RowHandle {
        try owner.refuseInsideBlock(table)
        return try await inner.insert(table: table, values: values)
    }
    func upsert(table: String, values: [String: TypedValue], conflictColumns: [String]) async throws -> RowHandle {
        try owner.refuseInsideBlock(table)
        return try await inner.upsert(table: table, values: values, conflictColumns: conflictColumns)
    }
    func update(table: String, values: [String: TypedValue], where predicate: StoragePredicate) async throws -> Int {
        try owner.refuseInsideBlock(table)
        return try await inner.update(table: table, values: values, where: predicate)
    }
    func delete(table: String, where predicate: StoragePredicate) async throws -> Int {
        try owner.refuseInsideBlock(table)
        return try await inner.delete(table: table, where: predicate)
    }
    func insertSync(table: String, values: [String: TypedValue]) async throws -> RowHandle {
        try owner.refuseInsideBlock(table)
        return try await inner.insertSync(table: table, values: values)
    }
    func upsertSync(table: String, values: [String: TypedValue], conflictColumns: [String]) async throws -> RowHandle {
        try owner.refuseInsideBlock(table)
        return try await inner.upsertSync(table: table, values: values, conflictColumns: conflictColumns)
    }
    func deleteSync(table: String, where predicate: StoragePredicate) async throws -> Int {
        try owner.refuseInsideBlock(table)
        return try await inner.deleteSync(table: table, where: predicate)
    }
    func query(table: String, where predicate: StoragePredicate?, orderBy: [OrderClause],
               limit: Int?, offset: Int?) async throws -> [StorageRow] {
        try await inner.query(table: table, where: predicate, orderBy: orderBy, limit: limit, offset: offset)
    }
    func query(table: String, where predicate: StoragePredicate?, orderBy: [OrderClause],
               limit: Int?, offset: Int?, columns: [String]?) async throws -> [StorageRow] {
        try await inner.query(table: table, where: predicate, orderBy: orderBy, limit: limit, offset: offset,
                              columns: columns)
    }
    func querySkipCorrupt(table: String, where predicate: StoragePredicate?, orderBy: [OrderClause],
                          limit: Int?, offset: Int?, columns: [String]?) async throws -> (rows: [StorageRow], skipped: Int) {
        try await inner.querySkipCorrupt(table: table, where: predicate, orderBy: orderBy, limit: limit,
                                         offset: offset, columns: columns)
    }
    func count(table: String, where predicate: StoragePredicate?) async throws -> Int {
        try await inner.count(table: table, where: predicate)
    }
    func countGrouped(table: String, groupBy: GroupKey, where predicate: StoragePredicate?) async throws -> [RowGroupCount] {
        try await inner.countGrouped(table: table, groupBy: groupBy, where: predicate)
    }
}

struct OuterBlobs: BlobStore {
    let inner: any BlobStore
    let owner: BlockHandleOnlyStorage

    func put(key: BlobKey, bytes: Data) async throws {
        try owner.refuseInsideBlock(key)
        try await inner.put(key: key, bytes: bytes)
    }
    func get(key: BlobKey) async throws -> Data? { try await inner.get(key: key) }
    func delete(key: BlobKey) async throws {
        try owner.refuseInsideBlock(key)
        try await inner.delete(key: key)
    }
    func exists(key: BlobKey) async throws -> Bool { try await inner.exists(key: key) }
    func size(key: BlobKey) async throws -> Int? { try await inner.size(key: key) }
    func listKeys() async throws -> [BlobKey] { try await inner.listKeys() }
}
