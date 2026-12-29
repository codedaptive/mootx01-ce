// SpanVectorStoreTests.swift
//
// Encoder span rows in the vectors table (ENCODER_RERANK_CONTRACT §3):
// writeSpanVectors / spanVectors / deleteSpanVectors / reclaimRetiredVectorRows.
//
// Failure modes pinned:
//   1. Round trip: 3 spans written under one item come back in index order
//      with their int8 bytes, scale and ext bounds intact. A port that stores
//      bytes without two's-complement conversion, drops the scale, or mangles
//      the ext JSON fails here.
//   2. Replace, never append: a second writeSpanVectors with 2 spans leaves
//      exactly 2 rows. A port that upserts by (item, index) leaves the stale
//      third span; a port that inserts without deleting hits the UNIQUE
//      constraint or returns 5 rows.
//   3. Reclaim: rows under a retired model id and rows at a non-serving
//      generation are deleted; serving rows of a live model survive.
//
// This file declares the suite and the round trip, receipt and replace cases. Reclaim and vacuum:
// +ReclaimAndVacuum; helpers: +Fixtures.

import Testing
import EngramLib
import Foundation
import PersistenceKit
@testable import SynapseKit

@Suite("SpanVectorStore", .serialized, .scratchDirectory)
struct SpanVectorStoreTests {
    @Test("three spans round-trip in index order with bounds, scale and bytes intact")
    func roundTrip() async throws {
        let store = try await makeStore()
        let now = Date(timeIntervalSince1970: 1_757_000_000)
        // Written out of order on purpose: the read path orders by vector_index.
        let spans = [
            span(2, [127, -127, 0, 5], scale: 0.0078, start: 60, end: 120),
            span(0, [1, -1, 2, -2], scale: 0.5, start: 0, end: 60),
            span(1, [-128, 127, 64, -64], scale: 0.25, start: 30, end: 90),
        ]
        try await store.writeSpanVectors(itemID: "item-a", modelID: "minilm-l6-v2-w60",
                                         modelVersion: "r1", spans: spans, filedAt: now)
        let rows = try await store.spanVectors(itemIDs: ["item-a", "item-missing"], modelID: "minilm-l6-v2-w60")
        #expect(rows.keys.sorted() == ["item-a"], "items without span rows are absent")
        let got = try #require(rows["item-a"])
        #expect(got.map(\.index) == [0, 1, 2])
        #expect(got[1].int8 == [-128, 127, 64, -64], "two's-complement bytes survive the BLOB round trip")
        #expect(got[1].scale == Float(0.25))
        #expect(got[2].startWord == 60 && got[2].endWord == 120 && got[2].contentVersion == "cv-2")
        // A different model id sees nothing: spans are keyed by model identity.
        let other = try await store.spanVectors(itemIDs: ["item-a"], modelID: "minilm-l6-v2-w150")
        #expect(other.isEmpty)
    }

    @Test("strict snapshot retains a malformed serving row and its receipt fails after a generation flip")
    func strictSnapshotReceipt() async throws {
        let store = try await makeStore()
        let now = Date(timeIntervalSince1970: 1_757_000_000)
        let model = "minilm-l6-v2-w60"
        try await store.writeSpanVectors(itemID: "strict-item", modelID: model, modelVersion: "r1", spans: [
            span(0, [1, 2, 3, 4], scale: 1, start: 0, end: 4),
            span(1, [5, 6, 7, 8], scale: 1, start: 2, end: 6),
            span(2, [9, 10, 11, 12], scale: 1, start: 4, end: 8),
        ], filedAt: now)
        _ = try await store.storage.rowStore.delete(
            table: "vectors",
            where: .and([
                .eq(Column(table: "vectors", name: "item_id"), .text("strict-item")),
                .eq(Column(table: "vectors", name: "model_id"), .text(model)),
                .eq(Column(table: "vectors", name: "vector_index"), .int(1)),
                .eq(Column(table: "vectors", name: "kind"), .int(Int64(VectorKind.int8.rawValue))),
                .eq(Column(table: "vectors", name: "generation"), .int(0)),
            ]))
        _ = try await store.storage.rowStore.insert(table: "vectors", values: [
            "id": .uuid(UUID()), "item_id": .text("strict-item"), "vector_index": .int(1),
            "model_id": .text(model), "model_version": .text("r1"),
            "kind": .int(Int64(VectorKind.int8.rawValue)), "dim": .int(4),
            "payload": .blob(Data([5, 6, 7, 8])), "scale": .float(1),
            "filed_at": .timestamp(now), "ext": .text("not-json"), "generation": .int(0),
        ])

        let receipt = try await store.strictSpanVectorSnapshot(itemIDs: ["strict-item"], modelID: model)
        #expect(receipt.servingGeneration == 0)
        #expect(receipt.rows["strict-item"]?.map(\.index) == [0, 2])
        #expect(receipt.malformedRows == [StrictSpanVectorMalformedRow(itemID: "strict-item", index: 1)])
        #expect(try await store.spanVectors(itemIDs: ["strict-item"], modelID: model)["strict-item"]?.count == 2,
                "the generic tolerant API keeps skipping the malformed row")
        #expect(try await store.revalidatesStrictSpanVectorSnapshot(receipt))

        _ = try await store.beginShadowGeneration(modelIDs: [model])
        try await store.publishShadowGeneration(modelIDs: [model])
        #expect(try await store.revalidatesStrictSpanVectorSnapshot(receipt) == false)
    }

    @Test("a second write replaces the span set; it never appends")
    func replaceNotAppend() async throws {
        let store = try await makeStore()
        let now = Date(timeIntervalSince1970: 1_757_000_000)
        let model = "minilm-l6-v2-w60"
        try await store.writeSpanVectors(itemID: "item-b", modelID: model, modelVersion: "r1", spans: [
            span(0, [1, 2], scale: 1, start: 0, end: 60),
            span(1, [3, 4], scale: 1, start: 30, end: 90),
            span(2, [5, 6], scale: 1, start: 60, end: 100),
        ], filedAt: now)
        try await store.writeSpanVectors(itemID: "item-b", modelID: model, modelVersion: "r1", spans: [
            span(0, [9, 9], scale: 2, start: 0, end: 40),
            span(1, [8, 8], scale: 2, start: 20, end: 55),
        ], filedAt: now)
        let got = try #require(try await store.spanVectors(itemIDs: ["item-b"], modelID: model)["item-b"])
        #expect(got.count == 2, "stale span 2 must not survive the replace")
        #expect(got.map(\.int8) == [[9, 9], [8, 8]])
        #expect(got.map(\.endWord) == [40, 55])
        // Malformed input is rejected before any row changes.
        await #expect(throws: SynapseKitError.self) {
            try await store.writeSpanVectors(itemID: "item-b", modelID: model, modelVersion: "r1", spans: [
                span(0, [1, 2], scale: 1, start: 0, end: 60),
                span(1, [1, 2, 3], scale: 1, start: 30, end: 90),
            ], filedAt: now)
        }
        let after = try #require(try await store.spanVectors(itemIDs: ["item-b"], modelID: model)["item-b"])
        #expect(after.count == 2, "a rejected write leaves the prior span set in place")
        try await store.deleteSpanVectors(itemID: "item-b", modelID: model)
        #expect(try await store.spanVectors(itemIDs: ["item-b"], modelID: model).isEmpty)
    }
}
