// TieredContradictionSearchTests+PureCore.swift
// TieredContradictionSearchTests: pair key, clamp and fetch budgets, and lane ranking keys (suite declared in TieredContradictionSearchTests.swift).

import Testing
import Foundation
import LocusKit
@testable import SynapseKit
import SubstrateTypes
import SubstrateML
import PersistenceKit
import PersistenceKitInMemory
@testable import GeniusLocusKit

extension TieredContradictionSearchTests {

    // MARK: - Pair key (case canonicalization, cross-port pinned)

    @Test("pair key lowercases both ids and orders canonically — pinned literal parity with the Rust twin")
    func pairKeyCanonicalizesCaseAndOrder() {
        // Swift UUID.uuidString is UPPERCASE; Rust Uuid::to_string() is
        // lowercase (the connected-recall walk-lane case trap). The SAME fixture
        // strings and the SAME expected literal are pinned in the Rust
        // module test `tiered_pair_key_case_canonical` — if either port
        // drifts, one of the two pins breaks.
        #expect(TieredContradictionCore.pairKey("AAAA-1111", "bbbb-2222")
                == "aaaa-1111||bbbb-2222")
        #expect(TieredContradictionCore.pairKey("bbbb-2222", "AAAA-1111")
                == "aaaa-1111||bbbb-2222")
        #expect(TieredContradictionCore.pairKey("AaAa-1111", "BBBB-2222")
                == TieredContradictionCore.pairKey("aaaa-1111", "bbbb-2222"))
        // Ordering is decided AFTER lowercasing: uppercase 'B' < 'a' in
        // raw byte order, but the canonical key still puts a-first.
        #expect(TieredContradictionCore.pairKey("BBBB-2222", "aaaa-1111")
                == "aaaa-1111||bbbb-2222")
    }

    @Test("ordered pair matches the key's canonical ordering")
    func orderedPairMatchesKeyOrdering() {
        let pair = TieredContradictionCore.orderedPair("BBBB-2222", "aaaa-1111")
        #expect(pair.a == "aaaa-1111")
        #expect(pair.b == "BBBB-2222")
        // Case-insensitive tie: total order falls back to raw compare.
        let tie = TieredContradictionCore.orderedPair("AbC", "aBc")
        #expect(tie.a == "AbC")
        #expect(tie.b == "aBc")
    }

    // MARK: - Clamp and fetch budgets

    @Test("topK clamps to the DoS ceiling; non-positive yields zero")
    func effectiveTopKClampsAndGuards() {
        #expect(TieredContradictionCore.effectiveTopK(0) == 0)
        #expect(TieredContradictionCore.effectiveTopK(-5) == 0)
        #expect(TieredContradictionCore.effectiveTopK(10) == 10)
        #expect(TieredContradictionCore.effectiveTopK(50) == 50)
        #expect(TieredContradictionCore.effectiveTopK(51) == 50)
        #expect(TieredContradictionCore.effectiveTopK(5000) == 50)
    }

    @Test("fetch budgets are K / 2K / 3K by tier")
    func fetchBudgets() {
        #expect(TieredContradictionCore.fetchBudget(for: .typedProven, topK: 7) == 7)
        #expect(TieredContradictionCore.fetchBudget(for: .lexicalStructural, topK: 7) == 14)
        #expect(TieredContradictionCore.fetchBudget(for: .lexicalValue, topK: 7) == 21)
    }

    // MARK: - Lane ranking keys

    @Test("lexical lanes rank by score descending, pairKey ascending on ties")
    func rankLexicalOrdersByScoreThenPairKey() {
        let low = Self.lexical(.lexicalValue, "cccc", "dddd", score: 0.50)
        let highA = Self.lexical(.lexicalValue, "aaaa", "bbbb", score: 0.90)
        let highB = Self.lexical(.lexicalValue, "eeee", "ffff", score: 0.90)
        let ranked = TieredContradictionCore.rankLexical([low, highB, highA])
        #expect(ranked == [highA, highB, low])
        // Deterministic: input permutation cannot change the output.
        #expect(TieredContradictionCore.rankLexical([highB, low, highA]) == ranked)
    }

    /// Proven findings for the tier-1 ranking tests, produced through
    /// the real pure sweep core (ConflictFinding has no test-reachable
    /// init in SubstrateML — building through `ConflictSweepCore.run`
    /// keeps the fixture honest).
    private static func provenPair(
        _ subject: String, _ d1: String, _ d2: String
    ) -> ConflictFinding {
        let facts = [
            KGFact(id: "\(subject)-f1", subject: subject, predicate: "Employer",
                   object: "Acme Robotics", sourceDrawerID: d1,
                   filedAt: Date(timeIntervalSince1970: 1_700_000_000)),
            KGFact(id: "\(subject)-f2", subject: subject, predicate: "Employer",
                   object: "Beta Corp", sourceDrawerID: d2,
                   filedAt: Date(timeIntervalSince1970: 1_700_000_000)),
        ]
        let report = ConflictSweepCore.run(
            facts: facts,
            eventTimeSecondsBySourceDrawer: [d1: 500, d2: 500],
            sensitivityRawBySourceDrawer: [
                d1: AdjectiveSensitivity.normal.rawValue,
                d2: AdjectiveSensitivity.normal.rawValue,
            ],
            acceptedSupersessionPairs: [],
            registry: .v01)
        return report.proven[0]
    }

    @Test("tier-1 ranks newest endpoint first, resultID on ties, unresolved last")
    func rankTier1RanksByRecencyThenResultID() {
        let older = Self.provenPair("Sarah Chen C0", "d1", "d2")
        let newer = Self.provenPair("Noor Haddad C1", "d3", "d4")
        let unresolved = Self.provenPair("Kim Osei C2", "d5", "d6")
        // The MAX endpoint decides: d2 is old but d1 is not — the pair's
        // most recent endpoint event is what "newest" means.
        let events: [String: Int64] = [
            "d1": 2_000, "d2": 100,
            "d3": 3_000, "d4": 100,
            // d5/d6 absent: no resolvable endpoint → ranks oldest.
        ]
        let ranked = TieredContradictionCore.rankAndTrimTier1(
            [unresolved, older, newer],
            eventTimeSecondsBySourceDrawer: events, topK: 10)
        #expect(ranked.count == 3)
        #expect(ranked[0].resultID == newer.outcome.resultID)
        #expect(ranked[1].resultID == older.outcome.resultID)
        #expect(ranked[2].resultID == unresolved.outcome.resultID)
        // The tier-1 shape: typed fields populated, lexical fields nil,
        // ceiling carried through unchanged.
        #expect(ranked[0].tier == .typedProven)
        #expect(ranked[0].score == nil)
        #expect(ranked[0].cueKind == nil)
        #expect(ranked[0].ruleID == newer.outcome.ruleID)
        #expect(ranked[0].coordinateDigest == newer.outcome.coordinateDigest)
        #expect(ranked[0].sensitivityCeilingRaw == newer.sensitivityCeilingRaw)

        // Trim respects topK.
        let trimmed = TieredContradictionCore.rankAndTrimTier1(
            [unresolved, older, newer],
            eventTimeSecondsBySourceDrawer: events, topK: 1)
        #expect(trimmed.count == 1)
        #expect(trimmed[0].resultID == newer.outcome.resultID)

        // Equal recency: resultID ascending decides, deterministically.
        let flat: [String: Int64] = [
            "d1": 500, "d2": 500, "d3": 500, "d4": 500, "d5": 500, "d6": 500,
        ]
        let tied = TieredContradictionCore.rankAndTrimTier1(
            [newer, unresolved, older],
            eventTimeSecondsBySourceDrawer: flat, topK: 10)
        let ids = tied.compactMap(\.resultID)
        #expect(ids == ids.sorted())
    }
}
