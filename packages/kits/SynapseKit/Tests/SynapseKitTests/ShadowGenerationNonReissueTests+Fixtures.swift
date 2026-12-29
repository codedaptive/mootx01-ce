// ShadowGenerationNonReissueTests+Fixtures.swift: storage, session, row and registry helpers of the suite.

import Testing
import Foundation
import EngramLib
import PersistenceKit
import PersistenceKitSQLite
@testable import SynapseKit

// MARK: - Helpers

/// Open a fresh scratch SQLite storage with the VectorStore schema applied.
func openNonReissueStorage() async throws -> any Storage {
    let storage = try makeScratchStorage()
    try await storage.open(schema: VectorStore.schemaDeclaration)
    return storage
}

/// Open one session over the SQLite file at `url`: a fresh storage and a fresh
/// VectorStore with nothing cached. Calling it again on the same URL models a
/// process restart.
func openNonReissueSession(url: URL) async throws -> (storage: any Storage, store: VectorStore) {
    let storage: any Storage = try SQLiteStorage(configuration: EstateConfiguration(
        estateID: UUID(),
        backend: .sqlite(url: url, busyTimeout: 5.0),
        residencyHint: .ramResident))
    try await storage.open(schema: VectorStore.schemaDeclaration)
    return (storage, VectorStore(storage: storage))
}

/// Write one binary row for `itemID` at whichever generation is active for
/// `modelID`: serving with no building shadow, the shadow while one builds.
func writeNonReissueRow(to store: VectorStore, itemID: String, modelID: String, seed: UInt64) async throws {
    try await store.addPayload(
        itemID: itemID,
        vectorIndex: 0,
        payload: VectorPayload(engram: Engram(blocks: seed, 0, 0, 0)),
        modelID: modelID,
        modelVersion: "v1",
        filedAt: Date(timeIntervalSince1970: 1_700_000_000)
    )
}

/// The raw `vector_generations` row for `modelID` as
/// (serving_generation, shadow_generation, shadow_state); a NULL column reads
/// as nil. nil when the model has no registry row.
func registryRow(
    storage: any Storage,
    modelID: String
) async throws -> (serving: Int64?, shadow: Int64?, state: String?)? {
    let rows = try await storage.rowStore.query(
        table: "vector_generations",
        where: .eq(Column(table: "vector_generations", name: "model_id"), .text(modelID)),
        orderBy: [], limit: nil, offset: nil
    )
    guard let row = rows.first else { return nil }
    var serving: Int64?
    var shadow: Int64?
    var state: String?
    if case let .int(g) = row["serving_generation"] ?? .null { serving = g }
    if case let .int(g) = row["shadow_generation"] ?? .null { shadow = g }
    if case let .text(s) = row["shadow_state"] ?? .null { state = s }
    return (serving, shadow, state)
}

/// Every `generation` value of the `vectors` rows for (modelID, itemID), read
/// straight from the table with no serving-generation filter.
func rawRowGenerations(storage: any Storage, modelID: String, itemID: String) async throws -> [Int64] {
    let rows = try await storage.rowStore.query(
        table: "vectors",
        where: .and([
            .eq(Column(table: "vectors", name: "model_id"), .text(modelID)),
            .eq(Column(table: "vectors", name: "item_id"), .text(itemID))
        ]),
        orderBy: [], limit: nil, offset: nil
    )
    var generations: [Int64] = []
    for row in rows {
        if case let .int(g) = row["generation"] ?? .null { generations.append(g) }
    }
    return generations.sorted()
}
