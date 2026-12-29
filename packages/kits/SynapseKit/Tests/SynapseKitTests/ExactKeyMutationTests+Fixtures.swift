// ExactKeyMutationTests+Fixtures.swift
//
// The store, engram, input and row-baseline helpers of ExactKeyMutationTests
// (ExactKeyMutationTests.swift).

import Testing
import EngramLib
import PersistenceKit
import PersistenceKitSQLite
import Foundation
@testable import SynapseKit

extension ExactKeyMutationTests {
    func makeStore() async throws -> (VectorStore, any Storage) {
        let storage = try makeScratchStorage()
        try await storage.open(schema: VectorStore.schemaDeclaration)
        return (VectorStore(storage: storage), storage)
    }

    func engram(_ seed: UInt64) -> Engram {
        Engram(blocks: seed, seed &* 3, seed &* 5, seed &* 7)
    }

    func binaryInput(
        item: String, model: String, version: String = "1.0.0", seed: UInt64
    ) -> VectorPayloadInput {
        VectorPayloadInput(
            itemID: item, vectorIndex: 0,
            payload: VectorPayload(engram: engram(seed)),
            modelID: model, modelVersion: version, filedAt: now)
    }

    func floatInput(
        item: String, model: String, version: String = "1.0.0", floats: [Float]
    ) -> VectorPayloadInput {
        VectorPayloadInput(
            itemID: item, vectorIndex: 1,
            payload: VectorPayload(floats: floats),
            modelID: model, modelVersion: version, filedAt: now)
    }

    /// Canonical baseline of every vector row, keyed for exact comparison.
    func rowBaseline(_ storage: any Storage) async throws -> [String: String] {
        let rows = try await storage.rowStore.query(
            table: "vectors", where: nil, orderBy: [], limit: nil, offset: nil)
        var out: [String: String] = [:]
        for row in rows {
            guard case let .text(item)? = row["item_id"],
                  case let .int(vectorIndex)? = row["vector_index"],
                  case let .text(model)? = row["model_id"] else { continue }
            let key = "\(model)|\(item)|\(vectorIndex)"
            // The payload bytes are the collateral-mutation detector.
            let payload = DatabaseInventory.canonicalValueEncoding(row["payload"] ?? .null)
            out[key] = payload
        }
        return out
    }
}
