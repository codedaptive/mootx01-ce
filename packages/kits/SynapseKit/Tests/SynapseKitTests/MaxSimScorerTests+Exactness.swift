// MaxSimScorerTests+Exactness.swift
//
// MaxSimScorer: min ties, determinism, the naive-reference exactness gate and a
// perfect match. Fixtures: MaxSimScorerTests+Fixtures.swift.

import Testing
import Foundation
import EngramLib
@testable import SynapseKit

/// Vector COLBERT-3 (§3.E): min-tie inside a doc is value-irrelevant.
///
/// Q = [0b00001111]
/// Doc 4 = [0b00001110, 0b00001101]   # both at hamming=1 from query token
///
/// Both doc tokens have hamming=1 from the query token → min=1 regardless
/// of which token we examine first → sim = 256 − 1 = 255 → score = 255.
///
/// This test gates that doc-token ordering does not affect the score value.
@Test("COLBERT-3: min-tie inside doc is value-irrelevant")
func colbert3MinTie() async throws {
    let scorer = MaxSimScorer()

    // Query: single token 0b00001111
    let q: [Engram] = [e8(0b00001111)]

    // Doc 4: both tokens at hamming distance 1 from the query token.
    // 0b00001110: one bit flipped (bit 0 cleared) → hamming=1.
    // 0b00001101: one bit flipped (bit 1 cleared) → hamming=1.
    let documents: [String: [Engram]] = [
        "doc4": [e8(0b00001110), e8(0b00001101)],
    ]

    let results = scorer.score(queryTokens: q, documents: documents, k: 1)

    #expect(results.count == 1)
    #expect(results[0].itemID == "doc4")
    // min hamming = 1, so sim = 255, score = 255.
    #expect(results[0].score == 255)
}

// MARK: - Determinism tests

/// Determinism: same inputs → identical output across multiple calls.
@Test("Determinism: repeated calls produce identical results")
func determinism() async throws {
    let scorer = MaxSimScorer()

    let q: [Engram] = [e8(0b10101010), e8(0b01010101)]
    let documents: [String: [Engram]] = [
        "a": [e8(0b11110000), e8(0b00001111)],
        "b": [e8(0b10101010)],
        "c": [e8(0b00000000), e8(0b11111111), e8(0b10101010)],
    ]

    let r1 = scorer.score(queryTokens: q, documents: documents, k: 3)
    let r2 = scorer.score(queryTokens: q, documents: documents, k: 3)
    let r3 = scorer.score(queryTokens: q, documents: documents, k: 3)

    #expect(r1 == r2)
    #expect(r2 == r3)
}

// MARK: - Exactness cross-check (reference gate)

/// Exactness gate: MaxSimScorer must match the naive double-loop reference
/// on random 256-bit Engram inputs across multiple seeds and doc set sizes.
///
/// This is the "exactness gate by brute force" from §4 of the reference.
/// The naive reference is the oracle; MaxSimScorer is gated against it.
@Test("Exactness gate: matches naive reference on random 256-bit Engrams")
func exactnessGate() async throws {
    let scorer = MaxSimScorer()

    // Simple deterministic xorshift64 for reproducible randomness.
    var rng: UInt64 = 0xCAFE_BABE_DEAD_BEEF

    func nextU64() -> UInt64 {
        rng ^= rng << 13
        rng ^= rng >> 7
        rng ^= rng << 17
        return rng
    }

    func randomEngram() -> Engram {
        Engram(blocks: nextU64(), nextU64(), nextU64(), nextU64())
    }

    // Run several (nDocs, nQueryTokens, nDocTokens, k) configurations.
    let configs: [(nDocs: Int, nQueryToks: Int, nDocToks: Int, k: Int)] = [
        (3, 2, 3, 2),
        (5, 3, 4, 3),
        (8, 1, 5, 4),
        (4, 4, 2, 10),  // k > nDocs: all docs returned
        (6, 2, 1, 3),
    ]

    for config in configs {
        // Build a random document set.
        var docs: [String: [Engram]] = [:]
        for i in 0..<config.nDocs {
            let tokens = (0..<config.nDocToks).map { _ in randomEngram() }
            docs["item\(i)"] = tokens
        }
        // Build random query tokens.
        let query = (0..<config.nQueryToks).map { _ in randomEngram() }

        // Score via MaxSimScorer and via naive reference.
        let scored = scorer.score(queryTokens: query, documents: docs, k: config.k)
        let reference = naiveMaxSim(queryTokens: query, documents: docs, k: config.k)

        // Must match in count, itemID, and score for every position.
        #expect(scored.count == reference.count,
                "config \(config): count mismatch \(scored.count) vs \(reference.count)")
        for (s, r) in zip(scored, reference) {
            #expect(s.itemID == r.itemID,
                    "config \(config): itemID mismatch \(s.itemID) vs \(r.itemID)")
            #expect(s.score == r.score,
                    "config \(config): score mismatch \(s.score) vs \(r.score)")
        }
    }
}

/// Single-token query, perfect match: score = 256, no Hamming loss.
@Test("Perfect match: score equals 256 for a single token with hamming=0")
func perfectMatch() async throws {
    let scorer = MaxSimScorer()

    let token = Engram(blocks: 0xDEAD_BEEF_CAFE_BABE, 0x1234_5678_9ABC_DEF0, 0, 0)
    let documents: [String: [Engram]] = [
        "exact": [token],                    // identical → hamming=0 → sim=256
        "other": [Engram(blocks: 0, 0, 0, 0)],  // all-zero → hamming varies
    ]

    let results = scorer.score(queryTokens: [token], documents: documents, k: 2)
    #expect(results[0].itemID == "exact")
    #expect(results[0].score  == 256)
}
