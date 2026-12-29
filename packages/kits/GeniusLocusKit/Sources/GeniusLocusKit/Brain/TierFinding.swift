import Foundation
import LocusKit
import SubstrateML

// MARK: - Findings

/// One finding in a tiered report. A tagged union in struct clothing:
/// tiers 2/3 carry the lexical fields (cueKind, score, snippets) and
/// tier 1 carries the typed-proof fields (ruleID, resultID,
/// coordinateDigest, sensitivityCeilingRaw); the other side's fields
/// are nil. Kept as one flat type so the per-tier sections share a
/// report shape and the assembler stays generic over tiers.
public struct TierFinding: Sendable, Equatable {
    public let tier: ContradictionTier
    /// Case-canonical unordered drawer-pair key
    /// (`TieredContradictionCore.pairKey`) — the assembler's dedup
    /// identity across tiers.
    public let pairKey: String
    /// Endpoint drawer IDs in canonical order (case-insensitively
    /// smaller first, matching `pairKey`'s ordering). Original casing
    /// is preserved — these must round-trip to storage lookups.
    public let drawerA: String
    public let drawerB: String
    /// Tiers 2/3: `ConflictCueKind` raw value ("negation_asymmetry",
    /// ...). Tier 1: nil (a typed proof has a rule, not a cue).
    public let cueKind: String?
    /// Tier 1: the typed rule that proved the pair. Tiers 2/3: nil.
    public let ruleID: String?
    /// Tier 1: the version of `ruleID` that justified the proof.  The
    /// proposal lifecycle uses this as part of its same-tier renewal key;
    /// omitting it would collapse distinct rule revisions.
    public let ruleVersion: Int?
    /// Tiers 2/3: the cue score. Tier 1: nil — a typed proof has NO
    /// score; its lane ranks by endpoint recency, and the absence of a
    /// score is load-bearing (nothing may fold tiers into one ranked
    /// list by comparing across this field).
    public let score: Float?
    /// Tiers 2/3: endpoint content snippets, capped at
    /// `GeniusLocusKit.huntSnippetLimit` — the same bound the hunter's
    /// borderline feed carries. Ordered to match drawerA/drawerB.
    /// Tier 1: nil (typed findings never carry content).
    public let sourceSnippet: String?
    public let targetSnippet: String?
    /// Tier 1: pair-order-invariant stable result identity from the
    /// sweep's `ConflictOutcome`. Tiers 2/3: nil.
    public let resultID: String?
    /// Tier 1: the coordinate digest for redacted rendering (the
    /// restricted line names the coordinate only through this digest).
    /// Tiers 2/3: nil.
    public let coordinateDigest: String?
    /// Tier 1: the sweep's per-finding sensitivity ceiling, carried
    /// through UNCHANGED (raw `AdjectiveSensitivity` value, fail-closed
    /// to `.secret` upstream when unresolvable — see
    /// `ConflictSweepCore.ceiling`). Tiers 2/3: nil — their endpoints
    /// already passed the hunter's hardcoded `.elevated` ceiling
    /// before screening.
    public let sensitivityCeilingRaw: Int?
}
