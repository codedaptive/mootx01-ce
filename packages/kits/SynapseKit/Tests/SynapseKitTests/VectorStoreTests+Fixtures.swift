// VectorStoreTests+Fixtures.swift
//
// The store builders and the small corpus of VectorStoreTests (VectorStoreTests.swift).

import Testing
import EngramLib
import PersistenceKit
import PersistenceKitSQLite
import Foundation
import IntellectusLib
@testable import SynapseKit

extension VectorStoreTests {
    func makeStore() async throws -> VectorStore {
        let storage = try makeScratchStorage()
        try await storage.open(schema: VectorStore.schemaDeclaration)
        return VectorStore(storage: storage)
    }

    /// Files one binary row per item under model "m", for the literal-match tests.
    func makeStore(withItems items: [String]) async throws -> VectorStore {
        let store = try await makeStore()
        let t0 = Date(timeIntervalSince1970: 1_700_000_000)
        for item in items {
            try await store.addVector(
                itemID: item,
                engram: Engram(blocks: 1, 2, 3, 4),
                modelID: "m",
                modelVersion: "1",
                filedAt: t0)
        }
        return store
    }

    /// Helper: make a store with an overridden MIH threshold for tests
    /// that need to cross the boundary with a small corpus.
    func makeStore(mihThreshold: UInt32) async throws -> VectorStore {
        let storage = try makeScratchStorage()
        try await storage.open(schema: VectorStore.schemaDeclaration)
        return VectorStore(storage: storage, mihThreshold: mihThreshold)
    }

    /// Helper: load a small corpus into `store` under `modelID`. The
    /// engrams differ in low bits so Hamming distance from the probe
    /// (all zeros) is determined by `popcount(engram)`.
    func seedCorpus(_ store: VectorStore,
                            modelID: String = "minilm") async throws {
        // Hamming distance from zero-engram:
        //   alpha:   1 bit  (block0 = 0x1)
        //   bravo:   2 bits (block0 = 0x3)
        //   charlie: 3 bits (block0 = 0x7)
        //   delta:   4 bits (block0 = 0xF)
        let entries: [(String, UInt64)] = [
            ("alpha-doc",   0x1),
            ("bravo-doc",   0x3),
            ("charlie-doc", 0x7),
            ("delta-doc",   0xF),
        ]
        let now = Date(timeIntervalSince1970: 1_700_000_000)
        for (item, bits) in entries {
            try await store.addVector(itemID: item,
                                engram: Engram(blocks: bits, 0, 0, 0),
                                modelID: modelID,
                                modelVersion: "1.0.0",
                                filedAt: now)
        }
    }
}
