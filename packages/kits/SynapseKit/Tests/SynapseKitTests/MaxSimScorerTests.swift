// MaxSimScorerTests.swift
//
// Conformance tests for MaxSimScorer.
//
// Test strategy:
//
//   1. Canonical spec vectors (§3.E COLBERT-1..3) — run through MaxSimScorer
//      and assert the exact ordered (itemID, score) results. These vectors pin
//      the expected integer scores and the ranking order including tie-break.
//
//      Note on W=8 adaptation: the retrieval algorithms reference §3.E uses
//      8-bit token fingerprints (W=8, sim = 8 − hamming) for legibility. The
//      production system uses 256-bit Engrams (W=256, sim = 256 − hamming).
//      For the conformance vectors we embed the 8-bit patterns into the low
//      byte of Engram block0 (all other bits zero). This makes the Hamming
//      distance between any two such Engrams identical to the Hamming distance
//      between the corresponding 8-bit patterns, and the MaxSim scores are
//      identical to those computed with W=8. The algorithm is identical; only
//      the token width differs, and we test with the real W=256 type.
//
//   2. Tie-break test — documents with equal MaxSim scores; asserts that
//      itemID ascending (MaxSim's own tie-break) breaks the tie correctly.
//
//   3. Determinism test — same inputs, multiple calls; asserts identical output.
//
//   4. Edge cases — empty query tokens, empty document token array, k=0,
//      empty document set.
//
//   5. Reference cross-check — for small random inputs, assert MaxSimScorer
//      produces identical results to a naive double-loop reference implementation
//      (exhaustive, independent of MaxSimScorer internals). This is the
//      "exactness gate by brute force" (§4 cross-cutting harness notes).

import Testing
import Foundation
import EngramLib
@testable import SynapseKit

// MARK: - §3.E Canonical vector tests

/// Vector COLBERT-1 (§3.E): basic MaxSim, 2 docs, exhaustive Exact-A.
///
/// Query:  Q  = [0b00000000, 0b11110000]
/// Doc 1:  D1 = [0b00000001, 0b11100000]
/// Doc 2:  D2 = [0b11111111, 0b00001111]
///
/// Doc1 score:
///   q0=0x00 → min(hamming(0x00,0x01)=1, hamming(0x00,0xE0)=3) = 1 → sim=255
///   q1=0xF0 → min(hamming(0xF0,0x01)=5, hamming(0xF0,0xE0)=1) = 1 → sim=255
///   total = 510
///
/// Doc2 score:
///   q0=0x00 → min(hamming(0x00,0xFF)=8, hamming(0x00,0x0F)=4) = 4 → sim=252
///   q1=0xF0 → min(hamming(0xF0,0xFF)=4, hamming(0xF0,0x0F)=8) = 4 → sim=252
///   total = 504
///
/// Note: the spec computes with W=8 (sim = 8 − hamming). We use W=256
/// (sim = 256 − hamming) because we embed 8-bit patterns in 256-bit Engrams.
/// The RANKING is identical. Absolute scores differ by an additive offset of
/// (256−8)=248 per query token — the test asserts the W=256 scores.
@Test("COLBERT-1: basic MaxSim, 2 docs, correct ranking")
func colbert1BasicMaxSim() async throws {
    let scorer = MaxSimScorer()

    // Query tokens: 0b00000000, 0b11110000
    let q: [Engram] = [e8(0b00000000), e8(0b11110000)]

    // Doc 1 tokens: 0b00000001, 0b11100000
    // Doc 2 tokens: 0b11111111, 0b00001111
    let documents: [String: [Engram]] = [
        "doc1": [e8(0b00000001), e8(0b11100000)],
        "doc2": [e8(0b11111111), e8(0b00001111)],
    ]

    let results = scorer.score(queryTokens: q, documents: documents, k: 2)

    #expect(results.count == 2)
    #expect(results[0].itemID == "doc1")
    #expect(results[1].itemID == "doc2")

    // Verify scores match the exhaustive formula.
    // doc1:
    //   q0 → distances to [0x01, 0xE0] = [hamming(0,1)=1, hamming(0,0xE0)=3] → min=1 → 255
    //   q1 → distances to [0x01, 0xE0] = [hamming(0xF0,0x01)=5, hamming(0xF0,0xE0)=1] → min=1 → 255
    //   score = 510
    #expect(results[0].score == 510)

    // doc2:
    //   q0 → distances to [0xFF, 0x0F] = [8, 4] → min=4 → 252
    //   q1 → distances to [0xFF, 0x0F] = [4, 8] → min=4 → 252
    //   score = 504
    #expect(results[1].score == 504)

    // Cross-check against naive reference.
    let ref = naiveMaxSim(queryTokens: q, documents: documents, k: 2)
    #expect(results[0].itemID == ref[0].itemID)
    #expect(results[0].score  == ref[0].score)
    #expect(results[1].itemID == ref[1].itemID)
    #expect(results[1].score  == ref[1].score)
}

/// Vector COLBERT-2 (§3.E): score tie broken by doc_id (itemID) ascending.
///
/// Same query and tokens as COLBERT-1, plus doc3 whose tokens are an exact
/// copy of doc1's tokens (so doc1 score = doc3 score = 510). k=2.
///
/// Expected top-2: [(doc1, 510), (doc3, 510)] — doc1 < doc3 alphabetically,
/// so doc1 wins the tie. doc2 (score=504) is excluded.
@Test("COLBERT-2: score tie broken by itemID ascending")
func colbert2TieBreak() async throws {
    let scorer = MaxSimScorer()

    let q: [Engram] = [e8(0b00000000), e8(0b11110000)]

    let documents: [String: [Engram]] = [
        "doc1": [e8(0b00000001), e8(0b11100000)],
        "doc2": [e8(0b11111111), e8(0b00001111)],
        "doc3": [e8(0b00000001), e8(0b11100000)],  // exact copy of doc1 tokens
    ]

    let results = scorer.score(queryTokens: q, documents: documents, k: 2)

    #expect(results.count == 2)
    // doc1 and doc3 both score 510; doc1 < doc3 alphabetically → doc1 first.
    #expect(results[0].itemID == "doc1")
    #expect(results[0].score  == 510)
    #expect(results[1].itemID == "doc3")
    #expect(results[1].score  == 510)
    // doc2 (score=504) must not appear in top-2.
    #expect(!results.map(\.itemID).contains("doc2"))
}
