import Foundation
import LocusKit
import SubstrateML

extension TieredContradictionCore {
    /// The synthesis assembly: three ranked+trimmed lane lists in,
    /// three deduplicated sections out.
    public struct SynthesisAssembly: Sendable, Equatable {
        public let tier1: [TierFinding]
        public let tier2: [TierFinding]
        public let tier3: [TierFinding]
        public let tier1Counts: TierLaneCounts
        public let tier2Counts: TierLaneCounts
        public let tier3Counts: TierLaneCounts
    }

    /// Assemble the synthesis report from the three lanes' fetched
    /// lists. Pure — no I/O, unit-testable on hand-built findings.
    ///
    /// Promotion: a pair present in a higher tier's FETCHED list is
    /// removed from every lower tier's candidates. Membership is keyed
    /// on the fetched list (not just the returned window) because a
    /// tier-1-proven pair is tier-1 CLASS even when the tier-1 section
    /// is full — rendering it lower down would misstate its epistemic
    /// standing. Tier 2 only loses pairs upward to tier 1; tier 3
    /// loses to both. (With the current single-cue screen a pair
    /// cannot sit in both lexical lanes at once — `ConflictCue`
    /// returns one kind — but the assembler stays generic rather than
    /// leaning on that: the tier-2-shadows-tier-3 rule is contract,
    /// not coincidence.)
    ///
    /// Backfill: each lower tier then fills to `topK` from its own
    /// over-fetch (the 2×/3× budgets exist for exactly this), and the
    /// count of findings that moved up from beyond the first `topK`
    /// ranks is recorded per tier.
    ///
    /// Sections are returned in tier order and NEVER merged into one
    /// ranked list: tiers are epistemic classes, and a strong tier-3
    /// never outranks a weak tier-1.
    public static func assembleSynthesis(
        tier1Fetched: [TierFinding],
        tier2Fetched: [TierFinding],
        tier3Fetched: [TierFinding],
        topK: Int
    ) -> SynthesisAssembly {
        // Tier 1 — the promotion target. Fetch budget is exactly topK,
        // nothing above it removes findings, so the section is the
        // fetched list (defensively re-trimmed) with zero promotion
        // and zero backfill by construction.
        let tier1 = Array(tier1Fetched.prefix(topK))
        let tier1Counts = TierLaneCounts(
            fetched: tier1Fetched.count, returned: tier1.count,
            promotedAway: 0, backfilled: 0)

        let tier1Keys = Set(tier1Fetched.map(\.pairKey))
        let (tier2, tier2Counts) = dedupeAndBackfill(
            tier2Fetched, removing: tier1Keys, topK: topK)

        let tier12Keys = tier1Keys.union(tier2Fetched.map(\.pairKey))
        let (tier3, tier3Counts) = dedupeAndBackfill(
            tier3Fetched, removing: tier12Keys, topK: topK)

        return SynthesisAssembly(
            tier1: tier1, tier2: tier2, tier3: tier3,
            tier1Counts: tier1Counts, tier2Counts: tier2Counts,
            tier3Counts: tier3Counts)
    }

    /// One lower lane's promotion + backfill step. Ranks are the input
    /// order (the lane was ranked before trimming); `backfilled`
    /// counts survivors whose original rank sat at or beyond `topK` —
    /// the findings the over-fetch existed to hold in reserve.
    private static func dedupeAndBackfill(
        _ fetched: [TierFinding],
        removing promotedKeys: Set<String>,
        topK: Int
    ) -> ([TierFinding], TierLaneCounts) {
        var promotedAway = 0
        var kept: [(rank: Int, finding: TierFinding)] = []
        for (rank, finding) in fetched.enumerated() {
            if promotedKeys.contains(finding.pairKey) {
                promotedAway += 1
            } else {
                kept.append((rank, finding))
            }
        }
        let window = kept.prefix(topK)
        let backfilled = window.filter { $0.rank >= topK }.count
        return (
            window.map(\.finding),
            TierLaneCounts(
                fetched: fetched.count, returned: window.count,
                promotedAway: promotedAway, backfilled: backfilled))
    }
}
