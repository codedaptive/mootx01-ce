// SynapseKitIntegrationTestSupport+BatchFloat.swift
//
// Batch float resident lanes (BatchFloatResidentTests): the shared fixture.

import Testing
import Foundation
import Synchronization
import EngramLib
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import PersistenceKitTestSupport
import PersistenceKitPostgreSQL
import PersistenceKitPostgreSQLTestSupport
@testable import SynapseKit

// MARK: - Batch float resident lanes

enum BatchFloatFixture {
    static let model = "batch-float-resident"
    static let now = Date(timeIntervalSince1970: 1_700_000_000)
    static let a: [Float] = [-1, 0, 0, 0]
    static let b: [Float] = [0, -1, 0, 0]
    static let c: [Float] = [0, 0, -1, 0]

    static func input(_ item: String, _ vector: [Float]) -> VectorPayloadInput {
        VectorPayloadInput(itemID: item, vectorIndex: 0, payload: VectorPayload(floats: vector),
                           modelID: model, modelVersion: "1", filedAt: now)
    }

    static func seed() async throws -> (any Storage, VectorStore) {
        let storage = try makeScratchStorage()
        try await storage.open(schema: VectorStore.schemaDeclaration)
        let store = VectorStore(storage: storage, hnswThreshold: 4)
        for i in 0..<8 {
            try await store.addPayload(itemID: "seed-\(i)", vectorIndex: 0,
                payload: VectorPayload(floats: [Float(i + 1), 1, 1, 0.25]),
                modelID: model, modelVersion: "1", filedAt: now)
        }
        try await store.rebuildHNSWIndex(for: model)
        _ = try await store.findNearestFloat(probe: [1, 1, 1, 0.25], modelID: model, limit: 1)
        return (storage, store)
    }
}
