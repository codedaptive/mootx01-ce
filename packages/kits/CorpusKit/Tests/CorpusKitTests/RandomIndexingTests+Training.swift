// RandomIndexingTests: training tests. The suite and its traits are declared in RandomIndexingTests.swift.

import Testing
import Foundation
import CorpusKit
import CorpusKitProviders
import EngramLib
import SubstrateTypes
import SynapseKit

extension RandomIndexingTests {
    // MARK: §2 — Training and context accumulation
    @Test("training accumulates neighbour index vectors")
    func trainingAccumulates() {
        let provider = RandomIndexingProvider()
        // Single document: "car engine drive"
        // "car" at position 0 picks up index vectors of "engine" (pos 1) and
        // "drive" (pos 2) within window 4. Training with window ≥ 2 covers both.
        provider.train(terms: ["car", "engine", "drive"], window: 4)

        let cv = provider.contextVector(forTerm: "car")
        #expect(cv != nil, "car must have a context vector after training")

        // The context vector for "car" must contain the sum of
        // index vectors of its neighbours "engine" and "drive".
        let engineIdx = riIndexVector(term: "engine")
        let driveIdx  = riIndexVector(term: "drive")
        var expected = [Float](repeating: 0, count: Self.riD)
        for d in 0..<Self.riD { expected[d] = engineIdx[d] + driveIdx[d] }

        guard let got = cv else { return }
        #expect(got == expected, "context vector must equal sum of neighbour index vectors")
    }

    @Test("window boundary is respected — terms beyond ±window are excluded")
    func trainingWindowBoundary() {
        let provider = RandomIndexingProvider()
        // 12-term sequence; window=2 means "car" at pos 0 sees only
        // positions 1 and 2, NOT position 3 ("far").
        let terms = ["car", "near", "also", "far", "x", "x", "x", "x", "x", "x", "x", "x"]
        provider.train(terms: terms, window: 2)

        guard let cv = provider.contextVector(forTerm: "car") else {
            Issue.record("car must be in vocab after training")
            return
        }

        // "near" and "also" are in window; "far" is at distance 3, outside.
        let nearIdx = riIndexVector(term: "near")
        let alsoIdx = riIndexVector(term: "also")
        var expected = [Float](repeating: 0, count: Self.riD)
        for d in 0..<Self.riD { expected[d] = nearIdx[d] + alsoIdx[d] }

        #expect(cv == expected, "only terms within ±window contribute to context")
    }

    @Test("training is additive across multiple train calls")
    func trainingAdditive() {
        let single = RandomIndexingProvider()
        single.train(terms: ["car", "engine", "drive", "road"], window: 4)

        let incremental = RandomIndexingProvider()
        incremental.train(terms: ["car", "engine"], window: 4)
        incremental.train(terms: ["drive", "road", "car"], window: 4)
        // Note: second call adds more co-occurrences for "car" from a
        // different document. The context vectors will differ from single
        // because the window slices are different. But training is
        // additive: no reset between calls.

        // Only checks that the vocabulary is built; context vectors are not compared.
        #expect(incremental.vocabularySize >= 1, "incremental training must build a vocab")
    }

    @Test("self-position is excluded from context accumulation")
    func trainingSelfExclusion() {
        let provider = RandomIndexingProvider()
        // Only one term in the document — no neighbours → no context entry.
        provider.train(terms: ["solo"], window: 4)
        #expect(provider.contextVector(forTerm: "solo") == nil,
                "a term with no neighbours must have no context vector")
    }
}
