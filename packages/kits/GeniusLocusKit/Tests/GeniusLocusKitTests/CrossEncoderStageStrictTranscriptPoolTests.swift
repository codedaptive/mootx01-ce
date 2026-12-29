// CrossEncoderStageStrictTranscriptPoolTests.swift
//
// `CrossEncoderStage.strictTranscriptPool`: the strict transcript recipe keeps
// a hit only when its capture sensitivity decodes fail-closed to normal or
// elevated and its content is a transcript, in incoming order.
//
// Rust twin: `strict_transcript_pool_provenance`.

import Foundation
import Testing
import LocusKit
@testable import GeniusLocusKit

@Suite("Strict transcript pool")
struct CrossEncoderStageStrictTranscriptPoolTests {
    private static let roleTurns = "User: alpha beta\nAssistant: gamma delta"

    private static func hit(_ id: String, provenanceSensitivity: Int64, content: String = roleTurns,
                            operational: Int64 = 0) -> RecallHit {
        let drawer = Drawer(id: id, content: content, parentNodeId: "room", addedBy: "test",
                            filedAt: Date(timeIntervalSince1970: 1_700_000_000), embeddingModelID: "e",
                            provenance: provenanceSensitivity << 30, operationalBitmap: operational)
        return RecallHit(id: id, drawer: drawer, sources: [.locusBitmap], score: .locus(1), explanation: [])
    }

    @Test("strict pool admits normal and elevated transcripts and refuses every other provenance raw, in order")
    func strictTranscriptPoolProvenance() {
        // ContentKind.transcript (2) at operational bits 6-11.
        let declaredTranscript: Int64 = 2 << 6
        let rows: [(hit: RecallHit, admitted: Bool)] = [
            (Self.hit("declared", provenanceSensitivity: 0, content: "A plain note.",
                      operational: declaredTranscript), true),
            (Self.hit("raw48", provenanceSensitivity: 48), false),
            (Self.hit("raw16", provenanceSensitivity: 16), true),
            (Self.hit("raw8", provenanceSensitivity: 8), false),
            (Self.hit("raw0", provenanceSensitivity: 0), true),
            (Self.hit("raw32", provenanceSensitivity: 32), false),
            (Self.hit("raw63", provenanceSensitivity: 63), false),
            (Self.hit("prose", provenanceSensitivity: 0, content: "A plain note."), false),
        ]
        let kept = CrossEncoderStage.strictTranscriptPool(rows.map(\.hit)).map(\.id)
        for row in rows {
            #expect(kept.contains(row.hit.id) == row.admitted, "\(row.hit.id)")
        }
        #expect(kept == ["declared", "raw16", "raw0"])
    }
}
