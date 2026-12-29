// Fusion+ScoredLists.swift
//
// The scored-list overload of `Fusion.fuse`: per-lane score lists become
// 1-based ranks and go through the rank-list overload.

import Foundation

extension Fusion {

    // MARK: - Scored-list overload (convenience)

    /// Fuse per-lane score lists (highest score = rank 1) into `[FusedHit]`.
    ///
    /// A convenience overload for callers that have per-lane scores and
    /// a pre-sorted order rather than pre-computed ranks. The position
    /// within each lane's array (0-based index) becomes the 1-based rank.
    /// The provided order is used as-is — callers are responsible for
    /// sorting their lists before passing (score descending, itemID
    /// ascending on ties, to match the universal tie-break rule).
    /// Duplicate itemIDs within the same lane are deduplicated: the
    /// first occurrence (best rank) is kept, same as the primary overload.
    ///
    /// - Parameters:
    ///   - scoredLists: For each lane, a score-sorted array of
    ///     `(itemID, score)` pairs where higher score is better and
    ///     index 0 corresponds to rank 1.
    ///   - weights: Weight per lane.
    ///   - rrfK: RRF smoothing constant. Must be > 0 (default 60).
    /// - Returns: `[FusedHit]` sorted by fusedScore DESC, itemID ASC.
    public static func fuse(
        scoredLists: [LaneTag: [(itemID: String, score: Float)]],
        weights: [LaneTag: Float],
        rrfK: Float = 60
    ) -> [FusedHit] {
        var rankedLists: [LaneTag: [(itemID: String, rank: Int)]] = [:]
        var laneScores: [LaneTag: [String: Float]] = [:]

        for (lane, scoredList) in scoredLists {
            var ranked: [(itemID: String, rank: Int)] = []
            ranked.reserveCapacity(scoredList.count)
            var rawScores: [String: Float] = [:]
            rawScores.reserveCapacity(scoredList.count)

            for (idx, entry) in scoredList.enumerated() {
                // Position 0 in the array = rank 1.
                ranked.append((itemID: entry.itemID, rank: idx + 1))
                rawScores[entry.itemID] = entry.score
            }

            rankedLists[lane] = ranked
            laneScores[lane] = rawScores
        }

        return fuse(
            rankedLists: rankedLists,
            laneScores: laneScores,
            weights: weights,
            rrfK: rrfK
        )
    }
}
