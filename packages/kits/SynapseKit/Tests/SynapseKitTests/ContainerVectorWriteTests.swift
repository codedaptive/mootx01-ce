// ContainerVectorWriteTests.swift
//
// Container-vector writes: a single upsert is a one-element batch. A write
// refused for an invalid upsert or stale span generation writes no row;
// post-commit resident bookkeeping can still fail after rows are committed.
//
// Helpers: +Fixtures; the storage that changes the generation mid-call: +GenerationChangeStorage over
// +GenerationChangeRows.

import Foundation
import PersistenceKit
import PersistenceKitTestSupport
import Synchronization
import Testing
@testable import SynapseKit

@Suite("Container vector batch writes", .scratchDirectory)
struct ContainerVectorWriteTests {
    @Test("a batch publishes and retires exactly as the single calls do, and an invalid batch writes nothing")
    func batchMatchesSingleCalls() async throws {
        let store = try await makeStore()
        let generation = try await store.servingGeneration(for: "span-m")
        let now = Date(timeIntervalSince1970: 1_800_000_000)
        func upsert(_ node: String, _ revision: String, _ values: [Float] = [1, 0]) -> ContainerVectorWrite {
            .upsert(nodeID: node, spanModelID: "span-m", spanGeneration: generation, revision: revision,
                    modelVersion: "1", coefficients: values)
        }
        try await store.writeContainerVectors([upsert("a", "r1"), upsert("b", "r1")], now: now)
        #expect(try await found(store, generation, ["a": "r1", "b": "r1"]) == ["a", "b"])

        // Republish a under r2 and retire r1 in one batch.
        try await store.writeContainerVectors([upsert("a", "r2"),
            .delete(nodeID: "a", spanModelID: "span-m", spanGeneration: generation, revision: "r1")], now: now)
        #expect(try await found(store, generation, ["a": "r2"]) == ["a"])
        #expect(try await found(store, generation, ["a": "r1"]).isEmpty)

        // A non-finite upsert anywhere in the batch: nothing lands.
        await #expect(performing: {
            try await store.writeContainerVectors([upsert("c", "r1"), upsert("d", "r1", [.nan, 0])], now: now)
        }, throws: { error in
            if case .nonFiniteVector = error as? SynapseKitError { return true }
            return false
        })
        #expect(try await found(store, generation, ["c": "r1"]).isEmpty)
        // A span generation that is not the serving one: nothing lands.
        await #expect(throws: ContainerVectorError.generationChanged) {
            try await store.writeContainerVectors([.upsert(nodeID: "e", spanModelID: "span-m", spanGeneration: generation + 1,
                revision: "r1", modelVersion: "1", coefficients: [1, 0]), upsert("f", "r1")], now: now)
        }
        #expect(try await found(store, generation, ["f": "r1"]).isEmpty)
        try await store.writeContainerVectors([], now: now)
    }

    @Test("a single upsert whose span generation changes during the call writes nothing")
    func singleCallRefusedWhenGenerationChangesDuringCall() async throws {
        let storage = try makeScratchStorage()
        try await storage.open(schema: VectorStore.schemaDeclaration)
        let publisher = VectorStore(storage: storage)
        try await publisher.beginShadowGeneration(modelIDs: ["span-m"])
        try await publisher.publishShadowGeneration(modelIDs: ["span-m"])
        let wrapper = GenerationChangeStorage(backing: storage)
        let writer = VectorStore(storage: wrapper)
        let generation = try await writer.servingGeneration(for: "span-m")
        let modelID = VectorStore.containerModelID(spanModelID: "span-m", spanGeneration: generation, revision: "r1")
        wrapper.arm(modelID: modelID, generation: generation)

        await #expect(throws: ContainerVectorError.generationChanged) {
            try await writer.upsertContainerVector(nodeID: "a", spanModelID: "span-m", spanGeneration: generation,
                revision: "r1", modelVersion: "1", coefficients: [1, 0], now: Date(timeIntervalSince1970: 1_800_000_000))
        }
        #expect(wrapper.fired, "the registry row was changed after the container upsert")
        let rows = try await storage.rowStore.count(table: "vectors", where: .eq(
            Column(table: "vectors", name: "model_id"), .text(modelID)))
        #expect(rows == 0, "a refused single upsert leaves no row behind")
    }

    @Test("a single upsert whose span generation was retired by another store writes nothing")
    func singleCallRefusedWhenGenerationRetiredElsewhere() async throws {
        let storage = try makeScratchStorage()
        try await storage.open(schema: VectorStore.schemaDeclaration)
        let writer = VectorStore(storage: storage)
        let publisher = VectorStore(storage: storage)
        let now = Date(timeIntervalSince1970: 1_800_000_000)
        let generation = try await writer.servingGeneration(for: "span-m")
        try await publisher.beginShadowGeneration(modelIDs: ["span-m"])
        try await publisher.publishShadowGeneration(modelIDs: ["span-m"])
        #expect(try await publisher.servingGeneration(for: "span-m") == generation + 1)

        await #expect(throws: ContainerVectorError.generationChanged) {
            try await writer.upsertContainerVector(nodeID: "a", spanModelID: "span-m",
                spanGeneration: generation, revision: "r1", modelVersion: "1", coefficients: [1, 0], now: now)
        }
        let rows = try await storage.rowStore.count(table: "vectors", where: .eq(
            Column(table: "vectors", name: "model_id"),
            .text(VectorStore.containerModelID(spanModelID: "span-m", spanGeneration: generation, revision: "r1"))))
        #expect(rows == 0, "a refused single upsert leaves no row behind")
    }

    /// The writer's cached serving generation is stale: another store on the
    /// same storage published the span model's next generation. The batch's
    /// generation check reads the registry inside the transaction, so the
    /// refusal rolls every row back.
    @Test("a batch whose span generation was retired by another store writes nothing")
    func batchRefusedWhenGenerationRetiredElsewhere() async throws {
        let storage = try makeScratchStorage()
        try await storage.open(schema: VectorStore.schemaDeclaration)
        let writer = VectorStore(storage: storage)
        let publisher = VectorStore(storage: storage)
        let now = Date(timeIntervalSince1970: 1_800_000_000)
        let generation = try await writer.servingGeneration(for: "span-m")
        try await publisher.beginShadowGeneration(modelIDs: ["span-m"])
        try await publisher.publishShadowGeneration(modelIDs: ["span-m"])
        #expect(try await publisher.servingGeneration(for: "span-m") == generation + 1)

        await #expect(throws: ContainerVectorError.generationChanged) {
            try await writer.writeContainerVectors([.upsert(nodeID: "a", spanModelID: "span-m",
                spanGeneration: generation, revision: "r1", modelVersion: "1", coefficients: [1, 0])], now: now)
        }
        let rows = try await storage.rowStore.count(table: "vectors", where: .eq(
            Column(table: "vectors", name: "model_id"),
            .text(VectorStore.containerModelID(spanModelID: "span-m", spanGeneration: generation, revision: "r1"))))
        #expect(rows == 0, "a refused batch leaves no row behind")
    }
}
