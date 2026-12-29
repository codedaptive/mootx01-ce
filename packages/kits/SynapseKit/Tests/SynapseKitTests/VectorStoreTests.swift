// VectorStoreTests.swift
//
// The VectorStore CRUD suite: reopen over SQLite, the engram round trip, an unknown item and several
// models for one item. Its other cases live in extensions, one file per behaviour:
// +ItemReadsAndUpserts, +FindNearest, +FindNearestOrder, +FindByKeyword, +MIHThreshold,
// +MIHPerformance, +SchemaDeclaration and +ColumnProjection. Its helpers are in +Fixtures.

import Testing
import EngramLib
import PersistenceKit
import PersistenceKitSQLite
import Foundation
import IntellectusLib
@testable import SynapseKit

/// Tests for `VectorStore` — SQLite-backed CRUD over the `vectors`
/// table. Per spec I-4 every stored vector is tagged with the model
/// ID and version that produced it; the round-trip and multi-model
/// tests below enforce that invariant.
///
/// Each test creates a fresh on-disk SQLite store (makeScratchStorage) — the
/// real persistent backend, never the in-RAM one — so tests exercise the same
/// type round-trip production uses and do not share state.
///
/// Telemetry: addVector, findNearest, and findByKeyword emit telemetry via the
/// Intellectus global singleton when monitoring is enabled. Telemetry capture is
/// task-scoped, so events emitted by these tests never reach the sink a
/// telemetry test is capturing. These tests take no lock against that suite.
@Suite("VectorStore", .serialized, .scratchDirectory)
struct VectorStoreTests {
    /// Reopen regression: a vector stored over a real on-disk SQLite estate must
    /// remain searchable via `findNearest` after the store is dropped and a NEW
    /// VectorStore is opened on the same file (a process restart). Only an on-disk
    /// estate exercises the SQLite read-back forms (`.text` id, ISO-8601 `.text`
    /// filed_at) that `storedVector` must decode; the InMemory backend does not.
    @Test func findNearestSurvivesReopenSQLite() async throws {
        let url = scratchURL("synapsekit-reopen", "sqlite3")

        let engram = Engram(blocks: 0xDEAD_BEEF_CAFE_BABE,
                            0x0123_4567_89AB_CDEF,
                            0xFFFF_0000_FFFF_0000,
                            0x0000_FFFF_0000_FFFF)
        let now = Date(timeIntervalSince1970: 1_700_000_000)

        // First session: store a vector over a real SQLite estate, then drop
        // the store so nothing stays resident.
        do {
            let storage = try SQLiteStorage(configuration: EstateConfiguration(
                estateID: UUID(),
                backend: .sqlite(url: url, busyTimeout: 5.0)
            ))
            try await storage.open(schema: VectorStore.schemaDeclaration)
            let store = VectorStore(storage: storage)
            try await store.addVector(itemID: "drawer-reopen",
                                      engram: engram,
                                      modelID: "minilm",
                                      modelVersion: "1.0.0",
                                      filedAt: now)
        }

        // Second session: new VectorStore over the SAME on-disk estate. The
        // persisted vector must decode from the SQLite read-back primitives,
        // or findNearest returns nothing.
        let storage = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(),
            backend: .sqlite(url: url, busyTimeout: 5.0)
        ))
        try await storage.open(schema: VectorStore.schemaDeclaration)
        let reopened = VectorStore(storage: storage)
        let matches = try await reopened.findNearest(probe: engram, modelID: "minilm", limit: 5)

        #expect(matches.contains { $0.itemID == "drawer-reopen" && $0.distance == 0 })
    }

    /// Round-trip: bytes written via `addVector` match bytes read via
    /// `getVector`. Confirms the Engram BLOB encoding is lossless.
    @Test func testAddGetRoundTripPreservesEngramBytes() async throws {
        let store = try await makeStore()
        let engram = Engram(blocks: 0xDEAD_BEEF_CAFE_BABE,
                            0x0123_4567_89AB_CDEF,
                            0xFFFF_0000_FFFF_0000,
                            0x0000_FFFF_0000_FFFF)
        let now = Date(timeIntervalSince1970: 1_700_000_000)
        try await store.addVector(itemID: "drawer-A",
                            engram: engram,
                            modelID: "minilm",
                            modelVersion: "1.0.0",
                            filedAt: now)

        let fetched = try await store.getVector(itemID: "drawer-A",
                                          modelID: "minilm")
        #expect(fetched == engram)
    }

    /// Unknown item ID returns nil — `getVector` does not throw on
    /// missing rows, it surfaces absence as Optional.none.
    @Test func testGetVectorReturnsNilForUnknownItem() async throws {
        let store = try await makeStore()
        let result = try await store.getVector(itemID: "never-existed",
                                         modelID: "minilm")
        #expect(result == nil)
    }

    /// Two models for the same item: each is independently
    /// retrievable. Confirms model_id is part of the uniqueness key
    /// `(item_id, vector_index, model_id, generation)`; this test uses
    /// vector_index=0 and the serving generation for both.
    @Test func testMultipleModelsStoredForSameItem() async throws {
        let store = try await makeStore()
        let minilmEngram = Engram(blocks: 0x1111, 0x2222, 0x3333, 0x4444)
        let gemmaEngram  = Engram(blocks: 0xAAAA, 0xBBBB, 0xCCCC, 0xDDDD)
        let now = Date(timeIntervalSince1970: 1_700_000_100)

        try await store.addVector(itemID: "drawer-X",
                            engram: minilmEngram,
                            modelID: "minilm",
                            modelVersion: "1.0.0",
                            filedAt: now)
        try await store.addVector(itemID: "drawer-X",
                            engram: gemmaEngram,
                            modelID: "gemma",
                            modelVersion: "300m",
                            filedAt: now)

        let __r1 = try await store.getVector(itemID: "drawer-X",
                                           modelID: "minilm")
        #expect(__r1 == minilmEngram)
        let __r2 = try await store.getVector(itemID: "drawer-X",
                                           modelID: "gemma")
        #expect(__r2 == gemmaEngram)
    }
}
