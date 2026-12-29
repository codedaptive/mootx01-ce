// FloatTableScanTests+ResultParity.swift
//
// The float table scan returns the resident index's list: wide items, filters and
// mixed dimensions. The suite: FloatTableScanTests.swift.

import Testing
import EngramLib
import PersistenceKit
import PersistenceKitSQLite
import Foundation
@testable import SynapseKit

extension FloatTableScanTests {
    @Test func floatTableScanItemWiderThanAPageIsReadWhole() async throws {
        // One item holds more vectors than a page: the page holds nothing but
        // that item, so it is fetched whole and the scan moves on from it.
        let store = try await sqliteStore("wide", hint: .diskBacked)
        var rng = HNSWBuildRNG(state: 0x31DE)
        var batch: [VectorPayloadInput] = []
        for vectorIndex in 0..<9 {
            batch.append(Self.floatInput("wide-item", UInt32(vectorIndex), Self.vector(&rng, 6)))
        }
        for i in 0..<4 {
            batch.append(Self.floatInput("narrow-\(i)", 0, Self.vector(&rng, 6)))
            batch.append(Self.floatInput("zz-after-\(i)", 0, Self.vector(&rng, 6)))
        }
        try await store.addPayloads(batch)
        let probe = Self.vector(&rng, 6)

        await store.setFloatScanPageRowsForTesting(0)
        let reference = try await store.findNearestFloat(
            probe: probe, modelID: Self.scanModel, limit: 100, metric: .l2)
        #expect(reference.count == batch.count, "every stored vector is ranked")
        for rows in [1, 2, 3, 4] {
            await store.setFloatScanPageRowsForTesting(rows)
            let paged = try await store.findNearestFloat(
                probe: probe, modelID: Self.scanModel, limit: 100, metric: .l2)
            #expect(ranked(paged) == ranked(reference), "page rows=\(rows)")
        }
    }

    @Test func floatTableScanAcceptingFilterMatchesFilteredResidentResult() async throws {
        var rng = HNSWBuildRNG(state: 0xACCE_97)
        let corpus = Self.buildCorpus(items: 50, duplicates: false, rng: &rng) { Self.vector(&$0, 8) }
        let probe = Self.vector(&rng, 8)
        let scanStore = try await sqliteStore("scan", hint: .diskBacked)
        let indexStore = try await sqliteStore("index", hint: .ramResident)
        try await fillStore(scanStore, corpus)
        try await fillStore(indexStore, corpus)

        // Accept a scattered subset of the item ids.
        let accepted: @Sendable (String) -> Bool = { itemID in
            itemID.utf8.reduce(0) { $0 + Int($1) } % 3 != 0
        }
        for metric in [FloatMetric.cosine, .l2, .dot] {
            let everything = try await indexStore.findNearestFloat(
                probe: probe, modelID: Self.scanModel, limit: corpus.count + 5, metric: metric)
            let expected = Array(ranked(everything).filter { accepted($0.itemID) }.prefix(7))
            #expect(expected.count == 7, "the fixture accepts enough items")
            for rows in Self.pageRows {
                await scanStore.setFloatScanPageRowsForTesting(rows)
                let scanned = try await scanStore.findNearestFloat(
                    probe: probe, modelID: Self.scanModel, limit: 7, metric: metric,
                    acceptingItemID: accepted)
                #expect(ranked(scanned) == expected, "\(metric), page rows=\(rows)")
            }
        }
    }

    @Test func floatTableScanRanksOnlyVectorsOfTheProbeDimension() async throws {
        // A vector of another width cannot be compared with the probe; the
        // scan leaves it out rather than padding it.
        let store = try await sqliteStore("dims", hint: .diskBacked)
        var rng = HNSWBuildRNG(state: 0xD1)
        var batch: [VectorPayloadInput] = []
        for i in 0..<6 {
            batch.append(Self.floatInput("wide-\(i)", 0, Self.vector(&rng, 8)))
        }
        try await store.addPayloads([Self.floatInput("odd-width", 0, Self.vector(&rng, 3))])
        try await store.addPayloads(batch)
        let stored = try await store.getPayload(
            itemID: "odd-width", vectorIndex: 0, modelID: Self.scanModel)
        #expect(stored != nil,
                "the odd-width vector is stored, so leaving it out is the scan's doing")
        let probe = Self.vector(&rng, 8)

        for rows in [1, 0] {
            await store.setFloatScanPageRowsForTesting(rows)
            let hits = try await store.findNearestFloat(
                probe: probe, modelID: Self.scanModel, limit: 20, metric: .cosine)
            let ids = hits.map(\.itemID)
            #expect(hits.count == 6, "page rows=\(rows): \(ids)")
            #expect(!ids.contains("odd-width"), "page rows=\(rows): \(ids)")
        }
    }
}
