import CorpusKit
import CorpusKitWholeRecordDense
import EngramLib
import Foundation
import MootProductIdentity
import OSLog
import LocusKit
import SubstrateML
import SynapseKit

public extension GeniusLocusKit {
    // MARK: - unionBest lane

    /// Execute the multi-lane union recall with greedy MMR deduplication.
    ///
    /// Flow:
    /// 1. Compile a `RecallQuerySketch`.
    /// 2. Run the locus lane → frontierK hits.
    /// 3. Run the BM25 lane → frontierK hits (if corpus registered).
    /// 4. Run the vector lane → frontierK hits (if vectorStore and engram available).
    /// 5. Merge all hits into a `RecallCandidateBuffer` holding one slot per distinct
    ///    proposal, bounded only by the `recallPoolCeiling` denial-of-service guard.
    /// 5.5. Bulk-load non-tombstoned drawers from the estate into a `drawerIndex`.
    /// 5.6. Matrix scoring (fieldFit, coOccurrence, temporal columns).
    /// 5.7. Graph and preference scoring from pre-built cold-path caches.
    /// 6. Normalise score columns to [0, 1].
    /// 7. Compute a `RecallUnionProfile`.
    /// 8. Compute adaptive weights from sketch + profile.
    /// 8.5. Resolve the per-column budget (`RecallSignalBudget`): `signal:*`
    ///    exclusions and empty-store columns drop out and their budget is
    ///    redistributed over the remaining columns.
    /// 9. Score each candidate: weighted sum of normalised columns
    ///    + signal-agreement bonus (0.05 × popcount(sourceMask) / 5).
    /// 10. Greedy MMR (λ adaptive from `weights.diversity`, range 0.5–0.9): iteratively
    ///    pick the candidate that maximises λ·relevance − (1−λ)·ρ·maxSimilarityToSelected
    ///    (ρ: the step 8.5 redistribution factor under `.matrixAware`, 1.0 otherwise),
    ///    where similarity uses post-hydration content shingle overlap (3-gram Jaccard)
    ///    when drawer content is non-empty, and sourceMask bit-overlap Jaccard when
    ///    content is stripped (bitmapOnly hydration) or absent.
    /// 11. Build `RecallHit` array from `drawerIndex` in MMR-selected order,
    ///    applying `hydrationLevel` stripping via `applyHydration(_:level:)`.
    /// 12. Return `GLKRecallResult` with `unionProfile` populated.
    /// Scalars of one body the step 9.5 shingler reads at most. A body longer
    /// than the cap is shingled over its first 4,096 scalars: the
    /// character-3-gram Jaccard the MMR penalises near-duplicates with is a
    /// measure of the opening of the body, which is where a near-duplicate
    /// declares itself, and a set of at most 4,094 3-grams bounds every
    /// pairwise intersection in step 10.
    internal static let unionBestMMRBodyCapScalars = 4_096

    /// Aggregate scalars the step 9.5 shingler reads per query across the
    /// whole candidate view. The budget is split evenly: every body is
    /// shingled over the same prefix length, `min(cap, budget / bodies)`, so
    /// the shingle memory and the step 10 work (picks × the shingled scalars)
    /// are a constant of the build, not of the estate. An even split keeps
    /// one similarity measure for the whole pool. A body without a set in a
    /// pool of bodies with sets would fall to the sourceMask proxy, which
    /// reads a same-lane neighbour as an exact duplicate and a cross-lane
    /// neighbour as unrelated, and the MMR then drops the lane's real hits
    /// for the unrelated-looking ones; a shorter prefix on every body keeps
    /// the comparison symmetric. One million scalars is 244 full-cap bodies,
    /// or about 600 scalars each across the widest fused pool the lanes can
    /// supply (the lexical, locus and fingerprint lanes at the 256 frontier
    /// ceiling plus the 4x over-fetched dense lanes). Internal: the file is a
    /// public extension, so the access level is stated; tests reach it
    /// through `@testable import`.
    internal static let unionBestMMRShingleBudgetScalars = 1_000_000

    /// The shingle sets of the MMR body view under the budget. `bodies[i]` is
    /// the body of slot i (nil when the slot has none: a body-free tier or a
    /// candidate outside the frame-admissible pool). Every non-empty body is
    /// shingled over the same prefix, `min(unionBestMMRBodyCapScalars,
    /// unionBestMMRShingleBudgetScalars / non-empty bodies)` scalars. Returns
    /// one set per slot (nil where the slot has no body or an empty body) and
    /// whether the aggregate budget shortened the prefix below the cap for at
    /// least one body longer than the prefix (the cap alone shortening a body
    /// is the measure, not a truncation).
    internal static func unionBestMMRShingles(
        bodies: [String?]
    ) -> (sets: [Set<String>?], truncated: Bool) {
        let nonEmpty = bodies.reduce(0) { $0 + (($1?.isEmpty == false) ? 1 : 0) }
        let prefix = nonEmpty == 0
            ? unionBestMMRBodyCapScalars
            : min(unionBestMMRBodyCapScalars, unionBestMMRShingleBudgetScalars / nonEmpty)
        var sets = [Set<String>?](repeating: nil, count: bodies.count)
        var truncated = false
        for (i, body) in bodies.enumerated() {
            guard let body, !body.isEmpty else { continue }
            let scalars = body.unicodeScalars
            // `index(_:offsetBy:limitedBy:)` walks at most `prefix` scalars, so
            // a long body is never scanned whole.
            let longerThanPrefix = scalars.index(
                scalars.startIndex, offsetBy: prefix, limitedBy: scalars.endIndex
            ).map { $0 < scalars.endIndex } ?? false
            if longerThanPrefix && prefix < unionBestMMRBodyCapScalars {
                truncated = true
            }
            let capped = longerThanPrefix ? String(scalars.prefix(prefix)) : body
            sets[i] = ShingleSimilarity.shingles(capped)
        }
        return (sets, truncated)
    }
}
