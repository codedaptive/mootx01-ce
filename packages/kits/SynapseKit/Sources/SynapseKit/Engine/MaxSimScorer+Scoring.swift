import Foundation
import MootProductIdentity
import EngramLib
import OSLog

private let log = Logger(subsystem: MootProductIdentity.Logging.subsystem, category: "SynapseKit")

extension MaxSimScorer {
    // MARK: - Scoring

    /// Score every document against the query and return the top-k by MaxSim.
    ///
    /// Algorithm (Exact-A, retrieval algorithms reference §3.B):
    /// ```
    /// for each document D, iterated in ascending itemID order:
    ///     score = 0
    ///     for each query token q ∈ Q (input order):
    ///         minDist = min over d ∈ D of hamming(q, d)
    ///         score  += 256 − minDist
    /// sort (score DESC, itemID ASC), return first k.
    /// ```
    ///
    /// All Hamming calls go through `EngramLib.Session.distances` → SubstrateKernel.
    /// There is no XOR or popcount in this method (I-7 absolute).
    ///
    /// Edge cases:
    ///   - `queryTokens` empty: every document scores 0; ordering is itemID ASC.
    ///   - Document token array empty: every query token contributes 0 (no
    ///     candidate for the inner min; we define min-over-empty-set = 256, so
    ///     256 − 256 = 0). Documents with no tokens score 0.
    ///   - `k ≤ 0`: returns empty array.
    ///   - `documents` empty: returns empty array.
    ///
    /// - Parameters:
    ///   - queryTokens: Ordered array of Engram token fingerprints for the query.
    ///   - documents: Mapping from itemID to the document's Engram token array.
    ///   - k: Maximum results to return. Pass `Int.max` for the full ranked list.
    /// - Returns: Up to `k` MaxSimHit values sorted (score DESC, itemID ASC).
    public func score(
        queryTokens: [Engram],
        documents: [String: [Engram]],
        k: Int
    ) -> [MaxSimHit] {
        guard k > 0, !documents.isEmpty else { return [] }

        // Enumerate documents in ascending itemID order (§3.C rule 4).
        // Dictionary iteration order is undefined; sorting keys here ensures
        // deterministic enumeration regardless of hash-map internals.
        let sortedItemIDs = documents.keys.sorted()

        var results: [MaxSimHit] = []
        results.reserveCapacity(documents.count)

        for itemID in sortedItemIDs {
            // documents[itemID] is always non-nil because we iterate keys.
            let docTokens = documents[itemID]!
            let docScore = computeMaxSim(
                queryTokens: queryTokens,
                docTokens: docTokens
            )
            results.append(MaxSimHit(itemID: itemID, score: docScore))
        }

        // Sort: score DESC primary, itemID ASC tiebreak (MaxSim's own rule).
        // This sort is over the full scored set; truncation to k happens after
        // the total-order sort (§0.4 rule 4 — never truncate before sorting).
        results.sort { lhs, rhs in
            if lhs.score != rhs.score { return lhs.score > rhs.score }
            return lhs.itemID < rhs.itemID
        }

        if results.count > k {
            results = Array(results.prefix(k))
        }

        log.debug("MaxSimScorer: scored \(results.count) docs, k=\(k)")
        return results
    }

    // MARK: - Private

    /// Compute MaxSim(Q, D) for a single document.
    ///
    /// MaxSim(Q, D) = Σ_{q ∈ Q} (256 − min_{d ∈ D} hamming(q, d))
    ///
    /// All Hamming distances are delegated to `EngramLib.Session.distances`,
    /// which routes through SubstrateKernel — I-7 absolute. No XOR or popcount
    /// appears here.
    ///
    /// - Parameters:
    ///   - queryTokens: Query token fingerprints (may be empty → returns 0).
    ///   - docTokens: Document token fingerprints (may be empty → returns 0).
    /// - Returns: Integer MaxSim score for this document.
    private func computeMaxSim(
        queryTokens: [Engram],
        docTokens: [Engram]
    ) -> Int {
        guard !queryTokens.isEmpty, !docTokens.isEmpty else { return 0 }

        var totalScore = 0

        for queryToken in queryTokens {
            // Compute Hamming distances from this query token to all document
            // tokens in one batch call. The session's distances() method is the
            // I-7-compliant entry point: it dispatches to SubstrateKernel.
            //
            // distances returns one Int per docToken, same indexing. We only
            // need the minimum — we do not care which document token achieved it
            // (§3.C rule 2: min-ties are value-irrelevant).
            let distances = session.distances(probe: queryToken, candidates: docTokens)

            // distances is non-empty because docTokens is non-empty (checked above).
            // min() on a non-empty Swift collection is always non-nil.
            let minDist = distances.min()!

            // Integer similarity contribution (§3.C rule 1, §0.2 integer-only).
            // 256 − minDist is in [0, 256]; summing over |Q| tokens stays within Int.
            totalScore += 256 - minDist
        }

        return totalScore
    }
}
