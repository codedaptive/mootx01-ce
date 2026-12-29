// P02RepresentationTests+RankingAndReplacement.swift
//
// P02RepresentationTests: stored representation ranking and isolation, and a replacement resume that
// preserves the serving rows. The suite: P02RepresentationTests.swift; its helpers:
// P02RepresentationTests+Fixtures.swift and P02RepresentationTests+P02Fixture.swift.

import Foundation
import PersistenceKit
import PersistenceKitInMemory
import Testing
@testable import SynapseKit

extension P02RepresentationTests {
    @Test("each declared stored representation ranks its own vectors and rejects an incompatible query")
    func storedRepresentationRankingAndIsolation() async throws {
        let f = try P02Fixture.load()
        let vectors = VectorStore(storage: try await storage())
        for representation in RIRepresentation.allCases {
            for source in f.sources {
                try await vectors.addRIRepresentation(itemID: source.id, vectorIndex: 1,
                    vector: expanded(source.prefix, representation.dimensions), representation: representation, filedAt: now)
            }
        }
        for representation in RIRepresentation.allCases {
            let query = expanded(f.queryPrefix, representation.dimensions)
            let rows = try await vectors.findNearestRIRepresentation(probe: query, representation: representation,
                limit: f.sources.count, acceptingItemID: { _ in true })
            #expect(rows.map(\.itemID) == f.expectedRank)
            #expect(rows.allSatisfy { $0.modelID == representation.modelID })
            let admitted = try await vectors.findNearestRIRepresentation(probe: query, representation: representation,
                limit: 1, acceptingItemID: { $0 != "axis" })
            #expect(admitted.map(\.itemID) == ["near"])
            await #expect(throws: (any Error).self) {
                _ = try await vectors.findNearestRIRepresentation(probe: Array(query.dropLast()),
                    representation: representation, limit: 1, acceptingItemID: { _ in true })
            }
        }
    }

    @Test("interrupted int8 replacement preserves old reads and resumes without duplicate rows or FP32 reinterpretation")
    func replacementResumePreservesServingRows() async throws {
        let f = try P02Fixture.load()
        let backing = try await storage()
        let vectors = VectorStore(storage: backing)
        let target = RIRepresentation.int8_2048
        let baseline = RIRepresentation.fp32_2048
        let old = expanded(f.replacement.oldPrefix, target.dimensions)
        let replacement = expanded(f.replacement.newPrefix, target.dimensions)
        for profile in [baseline, target] {
            try await vectors.addRIRepresentation(itemID: f.replacement.sourceId, vectorIndex: 1,
                vector: old, representation: profile, filedAt: now)
        }
        _ = try await vectors.beginShadowGeneration(modelIDs: [target.modelID])
        try await vectors.addRIRepresentation(itemID: f.replacement.sourceId, vectorIndex: 1,
            vector: replacement, representation: target, filedAt: now)
        // Reconstruct the store from persisted registry/rows, dropping the first
        // actor's generation cache. Its incomplete shadow cannot become serving.
        let reopened = VectorStore(storage: backing)
        let prior = try await reopened.findNearestRIRepresentation(probe: old, representation: target, limit: 10,
            acceptingItemID: { _ in true })
        #expect(prior.count == 1 && prior.first?.distance == 0 && prior.first?.generation == 0)
        let resumed = try await reopened.beginShadowGeneration(modelIDs: [target.modelID])
        let generation = try #require(resumed[target.modelID])
        for _ in 0..<2 {
            try await reopened.addRIRepresentation(itemID: f.replacement.sourceId, vectorIndex: 1,
                vector: replacement, representation: target, filedAt: now)
        }
        try await reopened.publishShadowGeneration(modelIDs: [target.modelID])
        let next = try await reopened.findNearestRIRepresentation(probe: replacement, representation: target, limit: 10,
            acceptingItemID: { _ in true })
        #expect(next.map(\.itemID) == [f.replacement.sourceId])
        #expect(next.first?.distance == 0 && next.first?.generation == generation)
        let unchanged = try await reopened.findNearestRIRepresentation(probe: old, representation: baseline, limit: 10,
            acceptingItemID: { _ in true })
        #expect(unchanged.map(\.itemID) == [f.replacement.sourceId])
        #expect(unchanged.first?.distance == 0 && unchanged.first?.generation == 0)
    }
}
