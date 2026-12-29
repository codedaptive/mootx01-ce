// BatchFloatResidentSwapTests+Fixtures.swift
//
// The fixtures of BatchFloatResidentSwapTests (BatchFloatResidentSwapTests.swift).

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

extension BatchFloatResidentSwapTests {
    static let modelID = "swap-model-v1"

    func makeRNG(seed: UInt64) -> SplitMix64 { SplitMix64(state: seed) }

    /// Populate `store` with `count` unit float vectors of dimension 8 for
    /// `modelID`. Returns (itemIDs, vectors) in insertion order.
    @discardableResult
    func populateServing(
        store: VectorStore,
        modelID: String,
        count: Int,
        rng: inout SplitMix64,
        prefix: String
    ) async throws -> [(id: String, v: [Float])] {
        let now = Date(timeIntervalSince1970: 1_700_000_000)
        var corpus: [(id: String, v: [Float])] = []
        for i in 0..<count {
            let v = unitNormalized((0..<8).map { _ in rng.nextUnitFloat() })
            let id = "\(prefix)-\(i)"
            corpus.append((id: id, v: v))
            try await store.addPayload(
                itemID: id, vectorIndex: 0, payload: VectorPayload(floats: v),
                modelID: modelID, modelVersion: "1", filedAt: now)
        }
        return corpus
    }
}
