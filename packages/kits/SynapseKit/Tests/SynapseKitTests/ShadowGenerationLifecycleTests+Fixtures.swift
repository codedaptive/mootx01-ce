// ShadowGenerationLifecycleTests+Fixtures.swift: SQLite helpers of the lifecycle and reopen suites.

import Testing
import Foundation
import EngramLib
import PersistenceKit
import PersistenceKitSQLite
@testable import SynapseKit

// MARK: - Shared helpers

/// Open a fresh SQLite storage with the VectorStore schema applied.
func openVectorStorage() async throws -> any Storage {
    let storage = try makeScratchStorage()
    try await storage.open(schema: VectorStore.schemaDeclaration)
    return storage
}

/// Count rows in the vectors table for a specific (modelID, generation) pair.
/// Bypasses all VectorStore serving-generation filters so the result reflects
/// what is physically on disk, not what would be served to queries.
func rawVectorRowCount(
    storage: any Storage,
    modelID: String,
    generation: Int64
) async throws -> Int {
    let rows = try await storage.rowStore.query(
        table: "vectors",
        where: .and([
            .eq(Column(table: "vectors", name: "model_id"), .text(modelID)),
            .eq(Column(table: "vectors", name: "generation"), .int(generation))
        ]),
        orderBy: [], limit: nil, offset: nil
    )
    return rows.count
}

/// Query all distinct generation values present in the vectors table for a
/// given modelID. Used to assert the governing invariant without relying on
/// any serving-generation filter.
func distinctGenerations(
    storage: any Storage,
    modelID: String
) async throws -> Set<Int64> {
    let rows = try await storage.rowStore.query(
        table: "vectors",
        where: .eq(Column(table: "vectors", name: "model_id"), .text(modelID)),
        orderBy: [], limit: nil, offset: nil
    )
    var gens = Set<Int64>()
    for row in rows {
        if case let .int(g) = row["generation"] ?? .null { gens.insert(g) }
    }
    return gens
}

/// Count all rows for a given modelID across every generation in the vectors
/// table. Used by the generation-bound test to verify total row count does not
/// accumulate across successive reindex cycles.
func totalVectorRowCount(
    storage: any Storage,
    modelID: String
) async throws -> Int {
    let rows = try await storage.rowStore.query(
        table: "vectors",
        where: .eq(Column(table: "vectors", name: "model_id"), .text(modelID)),
        orderBy: [], limit: nil, offset: nil
    )
    return rows.count
}

/// Check whether a specific (modelID, itemID, generation) combination exists.
/// Used to assert item-level existence without relying on aggregate counts.
func vectorExistsForItem(
    storage: any Storage,
    modelID: String,
    itemID: String,
    generation: Int64
) async throws -> Bool {
    let rows = try await storage.rowStore.query(
        table: "vectors",
        where: .and([
            .eq(Column(table: "vectors", name: "model_id"), .text(modelID)),
            .eq(Column(table: "vectors", name: "item_id"), .text(itemID)),
            .eq(Column(table: "vectors", name: "generation"), .int(generation))
        ]),
        orderBy: [], limit: 1, offset: nil
    )
    return !rows.isEmpty
}

/// Binary vector payload using the canonical 256-bit Engram wire format
/// (4 × UInt64 little-endian = 32 bytes). Required by BruteForceIndex.
func binaryPayload(seed: UInt64 = 0) -> VectorPayload {
    VectorPayload(engram: Engram(blocks: seed, 0, 0, 0))
}

/// Write one binary vector row at whichever generation is currently active
/// (serving if no shadow; shadow if one is open).
func writeBinaryVector(
    to store: VectorStore,
    itemID: String,
    modelID: String,
    seed: UInt64 = 0
) async throws {
    try await store.addPayload(
        itemID: itemID,
        vectorIndex: 0,
        payload: binaryPayload(seed: seed),
        modelID: modelID,
        modelVersion: "v1",
        filedAt: Date(timeIntervalSince1970: 1_700_000_000)
    )
}
