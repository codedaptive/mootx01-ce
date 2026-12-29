// TieredContradictionSearchTests.swift
//
// Tiered contradiction lanes + synthesis assembler
// (Brain/GeniusLocusKit+tieredContradictionSearch.swift and Brain/TieredContradictionCore*.swift). The pure-core cases mirror
// the tests under rust/src/brain/tiered_contradiction_search/ one-for-one (pair-key
// case canonicalization with PINNED cross-port literals, clamp and
// fetch budgets, lane ranking keys, assembler promotion / backfill /
// exhaustion / determinism); the estate-level cases drive the real
// seams end-to-end: the shared hunt retrieval for tiers 2/3, the typed
// sweep for tier 1, single-tier no-dedup, and synthesis promotion.

import Testing
import Foundation
import LocusKit
@testable import SynapseKit
import SubstrateTypes
import SubstrateML
import PersistenceKit
import PersistenceKitInMemory
@testable import GeniusLocusKit

@Suite("TieredContradictionSearch")
struct TieredContradictionSearchTests {

    // MARK: - Pure-core fixtures

    /// Hand-built lexical finding (tiers 2/3). The internal memberwise
    /// init is reachable via @testable — the report shape is produced
    /// only by the verb in production.
    static func lexical(
        _ tier: ContradictionTier, _ a: String, _ b: String, score: Float
    ) -> TierFinding {
        let ordered = TieredContradictionCore.orderedPair(a, b)
        return TierFinding(
            tier: tier,
            pairKey: TieredContradictionCore.pairKey(a, b),
            drawerA: ordered.a, drawerB: ordered.b,
            cueKind: tier == .lexicalValue ? "value_divergence" : "negation_asymmetry",
            ruleID: nil, ruleVersion: nil, score: score,
            sourceSnippet: "s", targetSnippet: "t",
            resultID: nil, coordinateDigest: nil, sensitivityCeilingRaw: nil)
    }

    /// Hand-built tier-1 finding.
    static func typed(_ a: String, _ b: String, resultID: String) -> TierFinding {
        let ordered = TieredContradictionCore.orderedPair(a, b)
        return TierFinding(
            tier: .typedProven,
            pairKey: TieredContradictionCore.pairKey(a, b),
            drawerA: ordered.a, drawerB: ordered.b,
            cueKind: nil, ruleID: "employment.employer.v1", ruleVersion: 1, score: nil,
            sourceSnippet: nil, targetSnippet: nil,
            resultID: resultID, coordinateDigest: "digest-\(resultID)",
            sensitivityCeilingRaw: AdjectiveSensitivity.normal.rawValue)
    }

    /// Engram clusters: identical engrams are distance-0 kNN pairs;
    /// the three clusters sit > 64 bits apart so no cross-cluster
    /// candidates form.
    let near = Fingerprint256(
        block0: 0xAAAA, block1: 0xBBBB, block2: 0xCCCC, block3: 0xDDDD)
    let near2 = Fingerprint256(
        block0: 0x5555_5555_5555_5555, block1: 0x5555_5555_5555_5555,
        block2: 0, block3: 0)
}
