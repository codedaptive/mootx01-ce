// RecallFetchRowSetTests+Fixture.swift
//
// RecallFetchRowSetTests: the cross-port row-set fixture and the row both Hamming
// lanes list (suite declared in RecallFetchRowSetTests.swift).

import Foundation
import Testing
import LocusKit
import CorpusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import SynapseKit
import EngramLib
@testable import GeniusLocusKit
import GeniusLocusKitTestSupport

extension RecallFetchRowSetTests {

    @Test("a live Lane B and a tunnel to an excluded row give the cross-port fixture, both picks, low and high")
    func rowSetMatchesSharedFixture() async throws {
        let fx = try await openEstate(owner: "fetch-row-set-fixture", rows: Self.fixtureRows,
                                      tunnels: Self.fixtureTunnels)
        var lines: [String] = []
        for (pick, effort) in Self.combos { lines += try await comboTranscript(fx, pick: pick, effort: effort) }
        lines += try await jaccardTranscript(fx)
        let text = lines.joined(separator: "\n") + "\n"
        let name = "recall_fetch_row_set_fixture.txt"
        if let dir = ProcessInfo.processInfo.environment["GLK_FETCH_ROW_SET_RECORD_DIR"], !dir.isEmpty {
            try text.write(to: URL(fileURLWithPath: dir).appendingPathComponent(name), atomically: true, encoding: .utf8)
            return
        }
        let url = URL(fileURLWithPath: #filePath).deletingLastPathComponent().deletingLastPathComponent()
            .appendingPathComponent("Conformance/\(name)")
        let recorded = try String(contentsOf: url, encoding: .utf8)
        #expect(text == recorded)
    }

    @Test("a row both Hamming lanes list takes one place, at the higher score")
    func bothLanesRowTakesOnePlace() async throws {
        let fx = try await openEstate(owner: "fetch-row-set-dedupe", rows: Self.fixtureRows,
                                      tunnels: Self.fixtureTunnels)
        let f = try await fetch(fx, effort: .low)
        let ids = f.vectorHits.map(\.id)
        #expect(Set(ids).count == ids.count, "a row holds two places in the Hamming list")
        let hit = { (row: Int) in f.vectorHits.first { $0.id == fx.ids[row] } }
        #expect(hit(5)?.score.final == Float(256 - 8) / 256, "row 5 keeps its Lane B score (distance 8)")
        #expect(hit(5)?.score.hammingDistance == 8, "row 5 keeps its Lane B distance")
        #expect(hit(6)?.score.final == Float(256 - 12) / 256, "row 6 keeps its Lane A score (distance 12)")
        #expect(hit(6)?.score.hammingDistance == 12, "row 6 keeps its Lane A distance")
        // The admissible entries nearest first: 5 (8), 6 (12), 8 (16), 7 (30), 2 (70).
        #expect(f.vectorHits.map { fx.tags[$0.id] ?? "" } == ["tag5zz", "tag6zz", "tag8zz", "tag7zz", "tag2zz"])
        #expect(f.laneRanks[fx.ids[5]]?["hamming"] == 1)
        let slot = try #require(f.merged.idToIndex[fx.ids[5]])
        #expect(f.merged.hammingDistance[slot] == 8)
        let result = try await fx.kit.recall(fx.handle, request(directive: nil), now: Date(timeIntervalSince1970: 1_800_000_000))
        #expect(result.laneRanks[fx.ids[5]]?["hamming"] == 1)
    }
}
