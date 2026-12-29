// CrossEncoderPoolPickTests.swift
//
// The "pick" cases (listed in the RecallSettingsTests.swift header): both pool
// picks on the shared cross-port fixture. They are in this file.

import Foundation
import Testing
import LocusKit
import CorpusKit
import PersistenceKit
import PersistenceKitInMemory
import GeniusLocusKitTestSupport
@testable import GeniusLocusKit

@Suite("Cross-encoder pool pick")
struct CrossEncoderPoolPickTests {

    private struct Fixture: Decodable {
        struct Row: Decodable { let id: String; let ranks: [String: Int]; let raw: Float? }
        let pool: Int
        let rows: [Row]
        let expected_legacy: [String]
        let expected_score: [String]
    }

    @Test("both picks order the shared cross-port fixture exactly")
    func sharedFixture() throws {
        let url = URL(fileURLWithPath: #filePath).deletingLastPathComponent().deletingLastPathComponent()
            .appendingPathComponent("Conformance/cross_encoder_pool_pick_fixture.json")
        let fixture = try JSONDecoder().decode(Fixture.self, from: Data(contentsOf: url))
        let rows = fixture.rows.map { CrossEncoderStage.PoolRow(id: $0.id, laneRanks: $0.ranks, raw: $0.raw ?? .nan) }
        #expect(CrossEncoderStage.poolOrder(rows, pick: .legacy) == fixture.expected_legacy)
        #expect(CrossEncoderStage.poolOrder(rows, pick: .score) == fixture.expected_score)
        // The input order never matters: both orders are total.
        #expect(CrossEncoderStage.poolOrder(rows.reversed(), pick: .legacy) == fixture.expected_legacy)
        #expect(CrossEncoderStage.poolOrder(rows.reversed(), pick: .score) == fixture.expected_score)
        #expect(fixture.pool == 5)
    }
}
