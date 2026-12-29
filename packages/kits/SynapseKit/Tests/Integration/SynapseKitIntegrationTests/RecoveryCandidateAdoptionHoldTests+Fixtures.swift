// RecoveryCandidateAdoptionHoldTests+Fixtures.swift
//
// The seeded row, the seeded recovery storage and the persisted live-item read of
// RecoveryCandidateAdoptionHoldTests (RecoveryCandidateAdoptionHoldTests.swift).

import Foundation
import Synchronization
import Testing
import EngramLib
import PersistenceKit
import PersistenceKitInMemory
@testable import SynapseKit

/// One `vectors` row for `itemID`: vector index 0, generation 0, model
/// "recovery-model" version "1", no scale, filed at 1_700_000_000. Built one
/// entry per statement so no single expression carries the type inference.
private func seedRow(itemID: String, payload: VectorPayload) -> [String: TypedValue] {
    var row: [String: TypedValue] = [:]
    row["id"] = .uuid(UUID())
    row["item_id"] = .text(itemID)
    row["vector_index"] = .int(0)
    row["model_id"] = .text("recovery-model")
    row["model_version"] = .text("1")
    row["kind"] = .int(Int64(payload.kind.rawValue))
    row["dim"] = .int(Int64(payload.dim))
    row["payload"] = .blob(Data(payload.bytes))
    row["scale"] = .null
    row["filed_at"] = .timestamp(Date(timeIntervalSince1970: 1_700_000_000))
    row["generation"] = .int(0)
    return row
}

/// Opens in-memory storage with the vector schema, writes an empty (stale)
/// sidecar at `sidecarURL`, then seeds rows for "new-a" and "new-b" with
/// `payload`, so the store must recover a candidate that holds both.
func makeSeededRecoveryStorage(sidecarURL: URL, payload: VectorPayload) async throws -> InMemoryStorage {
    let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
    try await storage.open(schema: VectorStore.schemaDeclaration)
    let staleSidecar = ResidentArrayStore(sidecarURL: sidecarURL)
    try await staleSidecar.rebuild(from: [], generations: [:])
    for itemID in ["new-a", "new-b"] {
        _ = try await storage.rowStore.upsert(
            table: "vectors",
            values: seedRow(itemID: itemID, payload: payload),
            conflictColumns: ["item_id", "vector_index", "model_id", "generation"])
    }
    return storage
}

/// Loads the sidecar at `sidecarURL` into its own `ResidentArrayStore` and
/// returns its live count and the item IDs of its untombstoned slots.
func loadPersistedLiveItems(sidecarURL: URL) async throws -> (liveCount: UInt32, liveItemIDs: Set<String>) {
    let independent = ResidentArrayStore(sidecarURL: sidecarURL)
    try await independent.load()
    let persisted: ResidentVectorArray = await independent.snapshot()
    var liveItemIDs: Set<String> = []
    for index in persisted.keys.indices where !persisted.isTombstoned(index) {
        liveItemIDs.insert(persisted.keys[index].itemID)
    }
    return (persisted.liveCount, liveItemIDs)
}
