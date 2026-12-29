import Foundation
import LocusKit
import SubstrateML

extension TieredContradictionCore {
    /// Rank + trim the tier-1 lane. Tier 1 has NO score — proofs do
    /// not come in strengths at this surface — so the lane ranks by
    /// the most recent endpoint event time (newest first): the proof
    /// whose evidence is freshest answers "what contradicts right now"
    /// best. Event times are EPOCH SECONDS (the sweep's KI-003 identity domain).
    /// Tie-break: `resultID` ascending — stable and pair-order-
    /// invariant by construction.
    ///
    /// A finding with NO resolvable endpoint event time ranks oldest
    /// (`Int64.min`): a hydration gap is not evidence of recency, and
    /// pushing unresolved findings down keeps them from crowding out
    /// findings with real timestamps. They are still returned when
    /// room remains — resolution failure redacts rank, not existence.
    public static func rankAndTrimTier1(
        _ findings: [ConflictFinding],
        eventTimeSecondsBySourceDrawer: [String: Int64],
        topK: Int
    ) -> [TierFinding] {
        let keyed = findings.map { finding -> (finding: ConflictFinding, latest: Int64) in
            let resolved = finding.outcome.sourceDrawerIDs
                .compactMap { eventTimeSecondsBySourceDrawer[$0] }
            return (finding, resolved.max() ?? Int64.min)
        }
        let ranked = keyed.sorted {
            if $0.latest != $1.latest { return $0.latest > $1.latest }
            return $0.finding.outcome.resultID < $1.finding.outcome.resultID
        }
        return ranked.prefix(topK).map { tierFinding(fromProven: $0.finding) }
    }

    /// Map one typed proven finding into the tier-1 report shape,
    /// carrying the sweep's sensitivity ceiling through unchanged.
    static func tierFinding(fromProven finding: ConflictFinding) -> TierFinding {
        // The evaluator always emits exactly two sorted sourceDrawerIDs
        // for a pairwise outcome; the verb guards count == 2 before
        // ranking, so the indexing here cannot trap.
        let ids = finding.outcome.sourceDrawerIDs
        let ordered = orderedPair(ids[0], ids[1])
        return TierFinding(
            tier: .typedProven,
            pairKey: pairKey(ordered.a, ordered.b),
            drawerA: ordered.a,
            drawerB: ordered.b,
            cueKind: nil,
            ruleID: finding.outcome.ruleID,
            ruleVersion: finding.outcome.ruleVersion,
            score: nil,
            sourceSnippet: nil,
            targetSnippet: nil,
            resultID: finding.outcome.resultID,
            coordinateDigest: finding.outcome.coordinateDigest,
            sensitivityCeilingRaw: finding.sensitivityCeilingRaw)
    }
}
