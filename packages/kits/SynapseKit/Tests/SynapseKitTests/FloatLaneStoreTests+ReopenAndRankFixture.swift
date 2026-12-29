// FloatLaneStoreTests+ReopenAndRankFixture.swift
//
// The float index survives a SQLite reopen; the rank fixture orders nearest and
// farthest as the Rust port does. The suite: FloatLaneStoreTests.swift; fixtures: FloatLaneStoreTests+Fixtures.swift.

import Testing
import EngramLib
import PersistenceKit
import PersistenceKitSQLite
import Foundation
@testable import SynapseKit

extension FloatLaneStoreTests {
    // MARK: - Reload after reopen

    @Test("resident float index rebuilds after store reopen (process restart)")
    func floatIndexSurvivesReopenSQLite() async throws {
        let url = scratchURL("synapsekit-float-reopen", "sqlite3")

        // Session 1: write float rows, then drop the store.
        do {
            let storage = try SQLiteStorage(configuration: EstateConfiguration(
                estateID: UUID(), backend: .sqlite(url: url, busyTimeout: 5.0)))
            try await storage.open(schema: VectorStore.schemaDeclaration)
            let store = VectorStore(storage: storage)
            try await store.addPayload(
                itemID: "near", vectorIndex: 0,
                payload: VectorPayload(floats: [1, 0, 0]),
                modelID: "m", modelVersion: "1", filedAt: Self.now)
            try await store.addPayload(
                itemID: "far", vectorIndex: 0,
                payload: VectorPayload(floats: [0, 0, 1]),
                modelID: "m", modelVersion: "1", filedAt: Self.now)
        }

        // Session 2: a brand-new store on the same file rebuilds the float
        // index from the table (the source of truth) on first search.
        let storage2 = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .sqlite(url: url, busyTimeout: 5.0)))
        try await storage2.open(schema: VectorStore.schemaDeclaration)
        let store2 = VectorStore(storage: storage2)
        let matches = try await store2.findNearestFloat(
            probe: [1, 0, 0], modelID: "m", limit: 2)
        #expect(matches.count == 2)
        #expect(matches[0].itemID == "near")
        #expect(matches[1].itemID == "far")
    }

    // MARK: - Cross-language rank fixture (Swift half)

    @Test("rank-identity fixture: Swift produces the canonical cosine order")
    func rankFixtureSwiftOrder() async throws {
        let store = try await makeStore()
        for (id, v) in FloatRankFixture.vectors {
            try await store.addPayload(
                itemID: id, vectorIndex: 0,
                payload: VectorPayload(floats: v),
                modelID: FloatRankFixture.modelID,
                modelVersion: FloatRankFixture.modelVersion,
                filedAt: Self.now)
        }
        let matches = try await store.findNearestFloat(
            probe: FloatRankFixture.probe,
            modelID: FloatRankFixture.modelID,
            limit: FloatRankFixture.vectors.count)
        #expect(matches.map(\.itemID) == FloatRankFixture.expectedOrder)
    }

    @Test("farthest rank-identity fixture: Swift produces the canonical anti-similarity order")
    func farthestRankFixtureSwiftOrder() async throws {
        let store = try await makeStore()
        for (id, v) in FloatRankFixture.vectors {
            try await store.addPayload(
                itemID: id, vectorIndex: 0,
                payload: VectorPayload(floats: v),
                modelID: FloatRankFixture.modelID,
                modelVersion: FloatRankFixture.modelVersion,
                filedAt: Self.now)
        }
        // findFarthestFloat surfaces the most DISSIMILAR rows first. The
        // canonical order is the reverse of the nearest fixture (no ties).
        let matches = try await store.findFarthestFloat(
            probe: FloatRankFixture.probe,
            modelID: FloatRankFixture.modelID,
            limit: FloatRankFixture.vectors.count)
        #expect(matches.map(\.itemID) == FloatRankFixture.expectedFarthestOrder)
    }
}
