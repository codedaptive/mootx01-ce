// ExactKeyMutationTests+Reconcile.swift
//
// ExactKeyMutationTests: reconcileModelVectors(modelID:expected:). The suite:
// ExactKeyMutationTests.swift; its helpers: ExactKeyMutationTests+Fixtures.swift.

import Testing
import EngramLib
import PersistenceKit
import PersistenceKitSQLite
import Foundation
@testable import SynapseKit

extension ExactKeyMutationTests {
    // MARK: - reconcileModelVectors(modelID:expected:)

    @Test func reconcileDeletesStaleUpsertsExpectedLeavesOthersAlone() async throws {
        let (store, storage) = try await makeStore()
        try await store.addPayloads([
            binaryInput(item: "stays", model: "model-a", seed: 1),
            binaryInput(item: "stale", model: "model-a", seed: 2),
            binaryInput(item: "other", model: "model-b", seed: 3)
        ])
        let before = try await rowBaseline(storage)

        let outcome = try await store.reconcileModelVectors(
            modelID: "model-a",
            expected: [
                binaryInput(item: "stays", model: "model-a", seed: 1),
                binaryInput(item: "fresh", model: "model-a", seed: 9)
            ])
        #expect(outcome.removed == 1)
        #expect(outcome.upserted == 2)

        let after = try await rowBaseline(storage)
        #expect(after["model-a|stale|0"] == nil)
        #expect(after["model-a|stays|0"] == before["model-a|stays|0"])
        #expect(after["model-a|fresh|0"] != nil)
        // The other model's partition is untouched byte for byte.
        #expect(after["model-b|other|0"] == before["model-b|other|0"])

        // Search coherence after the scoped rebuild.
        let hits = try await store.findNearest(
            probe: engram(9), modelID: "model-a", limit: 10)
        #expect(hits.contains { $0.itemID == "fresh" })
        #expect(!hits.contains { $0.itemID == "stale" })
    }

    @Test func reconcileRejectsCrossPartitionInputs() async throws {
        let (store, _) = try await makeStore()
        await #expect(throws: SynapseKitError.self) {
            try await store.reconcileModelVectors(
                modelID: "model-a",
                expected: [binaryInput(item: "x", model: "model-b", seed: 1)])
        }
    }

    @Test func reconcileIsIdempotent() async throws {
        let (store, storage) = try await makeStore()
        let expected = [
            binaryInput(item: "a", model: "model-a", seed: 1),
            binaryInput(item: "b", model: "model-a", seed: 2)
        ]
        try await store.reconcileModelVectors(modelID: "model-a", expected: expected)
        let first = try await rowBaseline(storage)
        let second = try await store.reconcileModelVectors(
            modelID: "model-a", expected: expected)
        #expect(second.removed == 0)
        let after = try await rowBaseline(storage)
        #expect(after == first)
    }
}
