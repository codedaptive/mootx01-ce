// SynapseKitTestSupport+ShadowReaders.swift
//
// Shadow mutation transaction: registry, vector, graph and token readers.

import Testing
import Foundation
import Synchronization
import EngramLib
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import PersistenceKitTestSupport
@testable import SynapseKit

struct RegistryRow: Equatable, Sendable {
    var serving: Int64
    var shadow: Int64?
    var state: String?
}

func registry(_ tap: TapStorage, _ model: String = Fixture.model) async throws -> RegistryRow? {
    let rows = try await tap.backing.rowStore.query(
        table: "vector_generations", where: .eq(Column(table: "vector_generations", name: "model_id"), .text(model)))
    guard let row = rows.first else { return nil }
    var found = RegistryRow(serving: 0)
    if case let .int(g)? = row["serving_generation"] { found.serving = g }
    if case let .int(g)? = row["shadow_generation"] { found.shadow = g }
    if case let .text(s)? = row["shadow_state"] { found.state = s }
    return found
}

func vectorCount(_ tap: TapStorage, _ model: String = Fixture.model, generation: Int64? = nil) async throws -> Int {
    var clauses: [StoragePredicate] = [.eq(Column(table: "vectors", name: "model_id"), .text(model))]
    if let generation { clauses.append(.eq(Column(table: "vectors", name: "generation"), .int(generation))) }
    return try await tap.backing.rowStore.count(table: "vectors", where: .and(clauses))
}

func generations(_ tap: TapStorage, item: String, _ model: String = Fixture.model) async throws -> [Int64] {
    let rows = try await tap.backing.rowStore.query(table: "vectors", where: .and([
        .eq(Column(table: "vectors", name: "item_id"), .text(item)),
        .eq(Column(table: "vectors", name: "model_id"), .text(model))]))
    return rows.compactMap { row -> Int64? in
        if case let .int(g)? = row["generation"] { return g }
        return nil
    }.sorted()
}

func graphRows(_ tap: TapStorage, _ model: String = Fixture.model, generation: Int64? = nil) async throws -> Int {
    var clauses: [StoragePredicate] = [.eq(Column(table: "hnsw_graph", name: "model_id"), .text(model))]
    if let generation { clauses.append(.eq(Column(table: "hnsw_graph", name: "generation"), .int(generation))) }
    return try await tap.backing.rowStore.count(table: "hnsw_graph", where: .and(clauses))
}

func storedToken(_ tap: TapStorage) async throws -> Int64? {
    try await readToken(tap.backing.rowStore)
}

func readToken(_ rows: any RowStore) async throws -> Int64? {
    let found = try await rows.query(
        table: "caller_tokens", where: .eq(Column(table: "caller_tokens", name: "name"), .text("corpus")))
    if case let .int(v)? = found.first?["value"] { return v }
    return nil
}

func writeToken(_ rows: any RowStore, _ value: Int64) async throws {
    try await rows.upsert(
        table: "caller_tokens", values: ["name": .text("corpus"), "value": .int(value)], conflictColumns: ["name"])
}

func mixedCase(_ table: String) -> String {
    table.split(separator: "_").map { $0.prefix(1).uppercased() + $0.dropFirst() }.joined(separator: "_")
}

func cosineTop(_ rows: [(id: String, v: [Float])], _ probe: [Float], _ k: Int) -> [String] {
    rows.map { row in (row.id, 1 - zip(row.v, probe).reduce(Float(0)) { $0 + $1.0 * $1.1 }) }
        .sorted { $0.1 < $1.1 }
        .prefix(k)
        .map(\.0)
}
