// MaxSimScorerTests+EdgeCases.swift
//
// MaxSimScorer edge cases: empty tokens, k = 0, empty documents, k truncation.
// Fixtures: MaxSimScorerTests+Fixtures.swift.

import Testing
import Foundation
import EngramLib
@testable import SynapseKit

// MARK: - Edge case tests

/// Empty query tokens: all documents score 0, ordered by itemID ASC.
@Test("Edge: empty query tokens → all documents score 0")
func emptyQueryTokens() async throws {
    let scorer = MaxSimScorer()

    let documents: [String: [Engram]] = [
        "z": [e8(0b11111111)],
        "a": [e8(0b00000000)],
        "m": [e8(0b10101010)],
    ]

    let results = scorer.score(queryTokens: [], documents: documents, k: 10)

    // All scores are 0. Order is itemID ASC (MaxSim's tie-break for equal scores).
    #expect(results.count == 3)
    for r in results { #expect(r.score == 0) }
    #expect(results.map(\.itemID) == ["a", "m", "z"])
}

/// Empty document token array: document scores 0 (no tokens to match against).
@Test("Edge: empty document token array → document scores 0")
func emptyDocumentTokens() async throws {
    let scorer = MaxSimScorer()

    let q: [Engram] = [e8(0b11110000)]
    let documents: [String: [Engram]] = [
        "empty": [],
        "normal": [e8(0b11110001)],
    ]

    let results = scorer.score(queryTokens: q, documents: documents, k: 2)

    #expect(results.count == 2)
    // "normal": q=0xF0, d=0xF1 → hamming=1 → sim=255 → score=255
    #expect(results[0].itemID == "normal")
    #expect(results[0].score  == 255)
    // "empty": no tokens → score=0
    #expect(results[1].itemID == "empty")
    #expect(results[1].score  == 0)
}

/// k=0 returns empty array.
@Test("Edge: k=0 returns empty")
func kZero() async throws {
    let scorer = MaxSimScorer()
    let results = scorer.score(
        queryTokens: [e8(0b11111111)],
        documents: ["doc": [e8(0b00000000)]],
        k: 0
    )
    #expect(results.isEmpty)
}

/// Empty documents dictionary returns empty array.
@Test("Edge: empty documents dictionary returns empty")
func emptyDocuments() async throws {
    let scorer = MaxSimScorer()
    let results = scorer.score(
        queryTokens: [e8(0b11111111)],
        documents: [:],
        k: 10
    )
    #expect(results.isEmpty)
}

/// k truncation: result count is min(k, documents.count).
@Test("Edge: k truncation returns min(k, count) results")
func kTruncation() async throws {
    let scorer = MaxSimScorer()

    let q: [Engram] = [e8(0b00000000)]
    let documents: [String: [Engram]] = [
        "a": [e8(0b00000001)],  // hamming=1, score=255
        "b": [e8(0b00000011)],  // hamming=2, score=254
        "c": [e8(0b00000111)],  // hamming=3, score=253
        "d": [e8(0b00001111)],  // hamming=4, score=252
    ]

    let r2 = scorer.score(queryTokens: q, documents: documents, k: 2)
    #expect(r2.count == 2)
    #expect(r2[0].itemID == "a")
    #expect(r2[1].itemID == "b")

    let r1 = scorer.score(queryTokens: q, documents: documents, k: 1)
    #expect(r1.count == 1)
    #expect(r1[0].itemID == "a")

    let r10 = scorer.score(queryTokens: q, documents: documents, k: 10)
    #expect(r10.count == 4)  // only 4 docs exist
}
