// NonFiniteVectorWriteTests+OtherWritePaths.swift
//
// NonFiniteVectorWriteTests: replaceModelVectors, reconcileModelVectors, the container writes, the
// span scale and the RI representation refuse non-finite floats. The suite:
// NonFiniteVectorWriteTests.swift; its helpers: NonFiniteVectorWriteTests+Fixtures.swift.

import Testing
import EngramLib
import Foundation
import PersistenceKit
@testable import SynapseKit

extension NonFiniteVectorWriteTests {
    @Test("replaceModelVectors with one non-finite vector leaves the model's rows as they were")
    func replaceModelVectorsRefusesNonFinite() async throws {
        let store = try await makeStore()
        try await store.addPayloads([floatInput("kept", [1, 0])])
        await #expect(performing: {
            try await store.replaceModelVectors(modelID: "f-m", [floatInput("x", [1, 1]), floatInput("y", [.infinity, 0])])
        }, throws: isNonFinite)
        #expect(try await store.getPayload(itemID: "kept", vectorIndex: 0, modelID: "f-m") != nil)
        #expect(try await store.getPayload(itemID: "x", vectorIndex: 0, modelID: "f-m") == nil)
    }

    @Test("reconcileModelVectors with one non-finite vector leaves the model's rows as they were")
    func reconcileModelVectorsRefusesNonFinite() async throws {
        let store = try await makeStore()
        try await store.addPayloads([floatInput("kept", [1, 0])])
        await #expect(performing: {
            try await store.reconcileModelVectors(modelID: "f-m", expected: [floatInput("x", [1, 1]), floatInput("y", [0, .nan])])
        }, throws: isNonFinite)
        #expect(try await store.getPayload(itemID: "kept", vectorIndex: 0, modelID: "f-m") != nil)
        #expect(try await store.getPayload(itemID: "x", vectorIndex: 0, modelID: "f-m") == nil)
    }

    @Test("container writes refuse non-finite coefficients with nonFiniteVector, single and batch")
    func containerWritesRefuseNonFinite() async throws {
        let store = try await makeStore()
        let generation = try await store.servingGeneration(for: "span-m")
        await #expect(performing: {
            try await store.upsertContainerVector(nodeID: "n", spanModelID: "span-m", spanGeneration: generation,
                                                  revision: "r1", modelVersion: "1", coefficients: [1, .nan], now: now)
        }, throws: isNonFinite)
        func upsert(_ node: String, _ values: [Float]) -> ContainerVectorWrite {
            .upsert(nodeID: node, spanModelID: "span-m", spanGeneration: generation, revision: "r1",
                    modelVersion: "1", coefficients: values)
        }
        await #expect(performing: {
            try await store.writeContainerVectors([upsert("a", [1, 0]), upsert("b", [-.infinity, 0])], now: now)
        }, throws: isNonFinite)
        let found = try await store.nearestContainers(queryVector: [1, 0], spanModelID: "span-m", spanGeneration: generation,
                                                      admittedRevisions: ["a": "r1", "b": "r1", "n": "r1"], limit: 10)
        #expect(found.isEmpty)
    }

    @Test("writeSpanVectors refuses a non-finite span scale and writes nothing")
    func spanScaleMustBeFinite() async throws {
        let store = try await makeStore()
        func span(_ index: UInt32, scale: Float) -> SpanVectorInput {
            SpanVectorInput(index: index, int8: [1, -1], scale: scale, startWord: 0, endWord: 4, contentVersion: "cv")
        }
        await #expect(performing: {
            try await store.writeSpanVectors([
                SpanVectorWrite(itemID: "ok", modelID: "s-m", modelVersion: "1", spans: [span(0, scale: 0.1)]),
                SpanVectorWrite(itemID: "bad", modelID: "s-m", modelVersion: "1", spans: [span(0, scale: .nan)]),
            ], filedAt: now)
        }, throws: isNonFinite)
        #expect(try await store.spanVectors(itemIDs: ["ok", "bad"], modelID: "s-m").isEmpty)
    }

    @Test("addRIRepresentation refuses a non-finite vector with nonFiniteVector")
    func riRepresentationRefusesNonFinite() async throws {
        let store = try await makeStore()
        for representation in RIRepresentation.allCases {
            var vector = [Float](repeating: 0.25, count: representation == .int8_512 ? 512 : 2048)
            vector[7] = .nan
            await #expect(performing: {
                try await store.addRIRepresentation(itemID: "ri", vectorIndex: 0, vector: vector,
                                                    representation: representation, filedAt: now)
            }, throws: isNonFinite)
            #expect(try await store.getPayload(itemID: "ri", vectorIndex: 0, modelID: representation.modelID) == nil)
        }
    }
}
