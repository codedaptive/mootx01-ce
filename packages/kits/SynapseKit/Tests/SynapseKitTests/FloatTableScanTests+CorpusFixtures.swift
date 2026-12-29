// FloatTableScanTests+CorpusFixtures.swift
//
// The parity corpus of FloatTableScanTests and the check that the scan matches
// the resident index. The suite: FloatTableScanTests.swift.

import Testing
import EngramLib
import PersistenceKit
import PersistenceKitSQLite
import Foundation
@testable import SynapseKit

extension FloatTableScanTests {
    // MARK: - Result parity with the resident float index

    /// One stored vector of a parity fixture.
    struct CorpusRow {
        let itemID: String
        let vectorIndex: UInt32
        let floats: [Float]
    }

    /// Item ids that sort differently by number, by text and by byte: the
    /// keyset paging resumes on the storage layer's own ordering, so the ids
    /// must exercise it.
    private static func corpusItemID(_ i: Int) -> String {
        switch i % 11 {
        case 3: return "Item \(i)"
        case 7: return "\u{e9}clair-" + String(format: "%03d", i)
        default: return String(format: "item-%03d", i)
        }
    }

    /// A corpus of `items` items. Every third item carries three vectors and
    /// every fifth carries two, so items span page boundaries. Items `i` and
    /// `i + items / 2` share the vector of vector index 0 when `duplicates`
    /// is set, so distances tie exactly and the payload hash, then the item
    /// id, decide the order.
    static func buildCorpus(
        items: Int, duplicates: Bool, rng: inout HNSWBuildRNG,
        makeVector: (inout HNSWBuildRNG) -> [Float]
    ) -> [CorpusRow] {
        var rows: [CorpusRow] = []
        for i in 0..<items {
            let vectors = i % 3 == 0 ? 3 : (i % 5 == 0 ? 2 : 1)
            for vectorIndex in 0..<vectors {
                let floats: [Float]
                if duplicates && i >= items / 2 && vectorIndex == 0 {
                    let twin = corpusItemID(i - items / 2)
                    floats = rows.first { $0.itemID == twin && $0.vectorIndex == 0 }!.floats
                } else {
                    floats = makeVector(&rng)
                }
                rows.append(CorpusRow(
                    itemID: corpusItemID(i), vectorIndex: UInt32(vectorIndex), floats: floats))
            }
        }
        return rows
    }

    /// Write `corpus` into `store` under `scanModel`, with a decoy row of a
    /// different model under every item id.
    func fillStore(_ store: VectorStore, _ corpus: [CorpusRow]) async throws {
        var batch: [VectorPayloadInput] = []
        for row in corpus {
            batch.append(Self.floatInput(row.itemID, row.vectorIndex, row.floats))
            if row.vectorIndex == 0 {
                // The decoy sits at the probe's own position, so a scan that
                // read it would rank it first.
                batch.append(Self.floatInput(
                    row.itemID, 0, row.floats, model: Self.decoyModel))
            }
        }
        try await store.addPayloads(batch)
    }

    /// A match reduced to what the order is made of.
    struct Ranked: Equatable {
        let itemID: String
        let distance: Int
    }

    func ranked(_ matches: [VectorMatch]) -> [Ranked] {
        matches.map { Ranked(itemID: $0.itemID, distance: $0.distance) }
    }

    /// Page sizes the parity checks run the scan at: a page per row, pages
    /// that cut multi-vector items mid-way, and the byte-budget default (0).
    static let pageRows = [1, 2, 3, 5, 0]

    /// Run every metric, both directions and several `k` against a diskBacked
    /// store (the table scan) and a ramResident store (the resident float
    /// index) holding the same corpus, at every page size, and require the
    /// same ordered list.
    func assertScanMatchesResidentIndex(_ corpus: [CorpusRow], _ probe: [Float]) async throws {
        let scanStore = try await sqliteStore("scan", hint: .diskBacked)
        let indexStore = try await sqliteStore("index", hint: .ramResident)
        try await fillStore(scanStore, corpus)
        try await fillStore(indexStore, corpus)

        let total = corpus.count
        for metric in [FloatMetric.cosine, .l2, .dot] {
            for k in [1, 4, 9, total + 5] {
                let fromIndex = try await indexStore.findNearestFloat(
                    probe: probe, modelID: Self.scanModel, limit: k, metric: metric)
                let fromIndexFar = try await indexStore.findFarthestFloat(
                    probe: probe, modelID: Self.scanModel, limit: k, metric: metric)
                #expect(await indexStore.floatIndexResident(for: Self.scanModel),
                        "the ramResident store must answer from the resident index, or the parity proves nothing")
                #expect(fromIndex.count == min(k, total))
                for rows in Self.pageRows {
                    await scanStore.setFloatScanPageRowsForTesting(rows)
                    let scanned = try await scanStore.findNearestFloat(
                        probe: probe, modelID: Self.scanModel, limit: k, metric: metric)
                    #expect(ranked(scanned) == ranked(fromIndex),
                            "nearest, \(metric), k=\(k), page rows=\(rows)")
                    let scannedFar = try await scanStore.findFarthestFloat(
                        probe: probe, modelID: Self.scanModel, limit: k, metric: metric)
                    #expect(ranked(scannedFar) == ranked(fromIndexFar),
                            "farthest, \(metric), k=\(k), page rows=\(rows)")
                    #expect(scanned.allSatisfy { $0.modelID == Self.scanModel })
                }
            }
        }
        #expect(!(await scanStore.floatIndexResident(for: Self.scanModel)),
                "the diskBacked store must scan the table")
    }
}
