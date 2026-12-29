// ContainerVectorWriteTests+GenerationChangeRows.swift
//
// The row store behind `GenerationChangeStorage`
// (ContainerVectorWriteTests+GenerationChangeStorage.swift).

import Foundation
import PersistenceKit
import PersistenceKitTestSupport
import Synchronization
import Testing
@testable import SynapseKit

struct GenerationChangeRows: RowStore {
    let backing: any RowStore
    let owner: GenerationChangeStorage

    func insert(table: String, values: [String: TypedValue]) async throws -> RowHandle {
        try await backing.insert(table: table, values: values)
    }
    func upsert(table: String, values: [String: TypedValue], conflictColumns: [String]) async throws -> RowHandle {
        let generation = owner.takeGeneration(table: table, values: values)
        let result = try await backing.upsert(table: table, values: values, conflictColumns: conflictColumns)
        if let generation {
            let changed = try await backing.update(table: "vector_generations", values: ["serving_generation": .int(generation + 1)],
                where: .eq(Column(table: "vector_generations", name: "model_id"), .text("span-m")))
            if changed == 1 { owner.markFired() }
        }
        return result
    }
    func update(table: String, values: [String: TypedValue], where predicate: StoragePredicate) async throws -> Int {
        try await backing.update(table: table, values: values, where: predicate)
    }
    func delete(table: String, where predicate: StoragePredicate) async throws -> Int {
        try await backing.delete(table: table, where: predicate)
    }
    func query(table: String, where predicate: StoragePredicate?, orderBy: [OrderClause], limit: Int?, offset: Int?) async throws -> [StorageRow] {
        try await backing.query(table: table, where: predicate, orderBy: orderBy, limit: limit, offset: offset)
    }
    func query(table: String, where predicate: StoragePredicate?, orderBy: [OrderClause], limit: Int?, offset: Int?, columns: [String]?) async throws -> [StorageRow] {
        try await backing.query(table: table, where: predicate, orderBy: orderBy, limit: limit, offset: offset, columns: columns)
    }
    func querySkipCorrupt(table: String, where predicate: StoragePredicate?, orderBy: [OrderClause], limit: Int?, offset: Int?, columns: [String]?) async throws -> (rows: [StorageRow], skipped: Int) {
        try await backing.querySkipCorrupt(table: table, where: predicate, orderBy: orderBy, limit: limit, offset: offset, columns: columns)
    }
    func count(table: String, where predicate: StoragePredicate?) async throws -> Int {
        try await backing.count(table: table, where: predicate)
    }
    func insertSync(table: String, values: [String: TypedValue]) async throws -> RowHandle {
        try await backing.insertSync(table: table, values: values)
    }
    func upsertSync(table: String, values: [String: TypedValue], conflictColumns: [String]) async throws -> RowHandle {
        try await backing.upsertSync(table: table, values: values, conflictColumns: conflictColumns)
    }
    func deleteSync(table: String, where predicate: StoragePredicate) async throws -> Int {
        try await backing.deleteSync(table: table, where: predicate)
    }
}
