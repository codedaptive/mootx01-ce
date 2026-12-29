import Foundation
import LocusKit
import SubstrateML

/// The pure sweep core: estate reads happen in the caller; everything here is
/// deterministic on its inputs. Kept separate so tests drive it without an estate.
public enum ConflictSweepCore {

    /// Run projection + index + evaluation.
    ///
    /// - Parameters:
    ///   - facts: All KGFacts scanned this sweep.
    ///   - eventTimeSecondsBySourceDrawer: Source-drawer event times in
    ///     EPOCH SECONDS (the caller owns the ms→s conversion, KI-003).
    ///   - sensitivityRawBySourceDrawer: Raw adjective-sensitivity per
    ///     source drawer — ONE of the two axes of the per-finding
    ///     redaction ceiling. The other axis, each fact's own
    ///     sensitivity, is read straight off `facts` and needs no
    ///     parameter (see the locator map built below).
    ///   - acceptedSupersessionPairs: Canonical pair keys (GLK
    ///     `pairKey` form) of drawer pairs joined by an ACTIVE
    ///     `supersedes` tunnel — the accepted-supersession input to the
    ///     evaluator (M0 §2: supersession converts overlap to
    ///     HistoricalSuccession only via an accepted tunnel or disjoint
    ///     validity).
    public static func run(
        facts: [KGFact],
        eventTimeSecondsBySourceDrawer: [String: Int64],
        sensitivityRawBySourceDrawer: [String: Int],
        acceptedSupersessionPairs: Set<String>,
        registry: ConflictRuleRegistry,
        bucketCap: Int = ConflictCoordinateIndex.defaultBucketCap
    ) -> ConflictProjectionSweepReport {
        let projection = ConflictProjector.project(
            facts: facts,
            eventTimeSecondsBySourceDrawer: eventTimeSecondsBySourceDrawer,
            registry: registry)
        var index = ConflictCoordinateIndex(bucketCap: bucketCap)
        index.insert(contentsOf: projection.signatures)

        // Each fact's OWN adjective sensitivity, keyed by the evidence
        // locator its signature carries. A KGFact has a sensitivity axis
        // independent of the drawer it was extracted from, so a
        // Restricted fact filed against a Normal drawer must still raise
        // the finding's ceiling.
        //
        // Keyed PER FACT, never folded into the drawer map. Several facts
        // routinely share one source drawer, and facts filed with no
        // source share the key "" — a drawer-keyed fold would push one
        // sensitive fact's tier onto every unrelated Normal fact behind
        // the same key. That over-redaction is not the safe direction: it
        // silently guts the contradiction surface this lane exists to
        // provide, and nothing surfaces the loss.
        //
        // Derived from `facts` rather than taken as a parameter so the
        // map is complete by construction — every signature in the index
        // was projected from this same array. A caller cannot hand in a
        // stale or partial map and blank the whole surface through the
        // fail-closed default below.
        var sensitivityRawByEvidenceLocator: [String: Int] = [:]
        for fact in facts {
            let locator = ConflictProjector.evidenceLocator(forFactID: fact.id)
            let raw = fact.adjectiveSensitivity.rawValue
            // Fold duplicates with MAX. Fact ids are unique in the
            // kg_facts table, but `run` is public and takes an arbitrary
            // array; on a repeated id the more sensitive reading wins.
            sensitivityRawByEvidenceLocator[locator] =
                max(sensitivityRawByEvidenceLocator[locator] ?? raw, raw)
        }

        var counts = ConflictSweepCounts()
        var proven: [ConflictFinding] = []
        var historical: [ConflictFinding] = []
        let pairs = index.pairs()

        for pair in pairs {
            let accepted = acceptedSupersessionPairs.contains(
                GeniusLocusKit.pairKey(pair.a.sourceDrawerID, pair.b.sourceDrawerID))
            let outcome = ConflictEvaluator.evaluate(
                pair.a, pair.b, registry: registry,
                acceptedSupersession: accepted)
            switch outcome.kind {
            case .agreement:
                counts.agreement += 1
            case .compatiblePlurality:
                counts.compatiblePlurality += 1
            case .historicalSuccession:
                counts.historicalSuccession += 1
                historical.append(ConflictFinding(
                    outcome: outcome,
                    sensitivityCeilingRaw: ceiling(
                        pair, sensitivityRawBySourceDrawer,
                        sensitivityRawByEvidenceLocator)))
            case .provenContradiction:
                counts.provenContradiction += 1
                proven.append(ConflictFinding(
                    outcome: outcome,
                    sensitivityCeilingRaw: ceiling(
                        pair, sensitivityRawBySourceDrawer,
                        sensitivityRawByEvidenceLocator)))
            case .candidateReview:
                counts.candidateReview += 1
            case .invalidInput, .irrelevant:
                counts.unknownOrInvalid += 1
            }
        }
        return ConflictProjectionSweepReport(
            diagnostics: projection.diagnostics,
            truncatedBuckets: index.truncatedBuckets,
            pairsEvaluated: pairs.count,
            counts: counts,
            proven: proven,
            historical: historical)
    }
}
