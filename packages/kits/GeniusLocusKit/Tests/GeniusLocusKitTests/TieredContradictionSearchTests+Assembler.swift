// TieredContradictionSearchTests+Assembler.swift
// TieredContradictionSearchTests: the synthesis assembler (suite declared in TieredContradictionSearchTests.swift).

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

    // MARK: - Synthesis assembler

    @Test("duplicates promote to the highest tier; lower tiers backfill from over-fetch")
    func assemblerPromotesToHighestTier() {
        let x = Self.typed("aaaa", "bbbb", resultID: "r-x")
        let xAsT3 = Self.lexical(.lexicalValue, "aaaa", "bbbb", score: 0.95)
        let y = Self.lexical(.lexicalValue, "cccc", "dddd", score: 0.80)
        let z = Self.lexical(.lexicalValue, "eeee", "ffff", score: 0.70)

        let assembly = TieredContradictionCore.assembleSynthesis(
            tier1Fetched: [x],
            tier2Fetched: [],
            tier3Fetched: [xAsT3, y, z],
            topK: 2)

        // The pair appears ONLY at tier 1.
        #expect(assembly.tier1 == [x])
        #expect(!assembly.tier3.contains { $0.pairKey == x.pairKey })
        // Tier 3 backfilled to topK from its over-fetch: z (rank 2, at
        // or beyond topK=2) moved up into the window.
        #expect(assembly.tier3 == [y, z])
        #expect(assembly.tier3Counts.fetched == 3)
        #expect(assembly.tier3Counts.returned == 2)
        #expect(assembly.tier3Counts.promotedAway == 1)
        #expect(assembly.tier3Counts.backfilled == 1)
        #expect(assembly.tier1Counts == TierLaneCounts(
            fetched: 1, returned: 1, promotedAway: 0, backfilled: 0))
    }

    @Test("a pair present in tier 2 is removed from tier 3")
    func assemblerTier2ShadowsTier3() {
        let w2 = Self.lexical(.lexicalStructural, "aaaa", "bbbb", score: 0.60)
        let w3 = Self.lexical(.lexicalValue, "aaaa", "bbbb", score: 0.90)
        let v = Self.lexical(.lexicalValue, "cccc", "dddd", score: 0.50)
        let assembly = TieredContradictionCore.assembleSynthesis(
            tier1Fetched: [], tier2Fetched: [w2], tier3Fetched: [w3, v], topK: 1)
        #expect(assembly.tier2 == [w2])
        #expect(assembly.tier3 == [v])
        #expect(assembly.tier3Counts.promotedAway == 1)
        #expect(assembly.tier3Counts.backfilled == 1)
    }

    @Test("promotion matches across ports' UUID casing — dedup keys on the canonical pair key")
    func assemblerPromotionMatchesAcrossCase() {
        // Tier-1 endpoints cased the Swift way (UPPERCASE), tier-3 the
        // Rust way (lowercase): still the same logical pair, still
        // promoted. This is the cross-tier leg of the UUID-case guard.
        let upper = Self.typed("AAAA-1111", "BBBB-2222", resultID: "r-upper")
        let lower = Self.lexical(.lexicalValue, "aaaa-1111", "bbbb-2222", score: 0.9)
        let assembly = TieredContradictionCore.assembleSynthesis(
            tier1Fetched: [upper], tier2Fetched: [], tier3Fetched: [lower], topK: 5)
        #expect(assembly.tier1 == [upper])
        #expect(assembly.tier3.isEmpty)
        #expect(assembly.tier3Counts.promotedAway == 1)
    }

    @Test("backfill exhaustion: a lane run dry returns a shorter section and the counts say so")
    func assemblerBackfillExhaustion() {
        let x = Self.typed("aaaa", "bbbb", resultID: "r-x")
        let xAsT3 = Self.lexical(.lexicalValue, "aaaa", "bbbb", score: 0.95)
        let assembly = TieredContradictionCore.assembleSynthesis(
            tier1Fetched: [x], tier2Fetched: [], tier3Fetched: [xAsT3], topK: 3)
        #expect(assembly.tier3.isEmpty)
        #expect(assembly.tier3Counts == TierLaneCounts(
            fetched: 1, returned: 0, promotedAway: 1, backfilled: 0))
        // Tier 2 was genuinely empty — zero everything, no invention.
        #expect(assembly.tier2Counts == TierLaneCounts(
            fetched: 0, returned: 0, promotedAway: 0, backfilled: 0))
    }

    @Test("sections never exceed topK even from a full over-fetch")
    func assemblerRespectsReturnWindows() {
        let fetched = (0..<4).map { i in
            Self.lexical(.lexicalStructural, "a\(i)", "b\(i)", score: 0.9 - Float(i) * 0.1)
        }
        let assembly = TieredContradictionCore.assembleSynthesis(
            tier1Fetched: [], tier2Fetched: fetched, tier3Fetched: [], topK: 2)
        #expect(assembly.tier2 == Array(fetched.prefix(2)))
        #expect(assembly.tier2Counts == TierLaneCounts(
            fetched: 4, returned: 2, promotedAway: 0, backfilled: 0))
    }

    @Test("assembler is deterministic on identical inputs")
    func assemblerDeterminism() {
        let t1 = [Self.typed("aaaa", "bbbb", resultID: "r-1")]
        let t2 = [Self.lexical(.lexicalStructural, "cccc", "dddd", score: 0.6)]
        let t3 = [
            Self.lexical(.lexicalValue, "aaaa", "bbbb", score: 0.9),
            Self.lexical(.lexicalValue, "eeee", "ffff", score: 0.5),
        ]
        let first = TieredContradictionCore.assembleSynthesis(
            tier1Fetched: t1, tier2Fetched: t2, tier3Fetched: t3, topK: 2)
        let second = TieredContradictionCore.assembleSynthesis(
            tier1Fetched: t1, tier2Fetched: t2, tier3Fetched: t3, topK: 2)
        #expect(first == second)
    }
}
