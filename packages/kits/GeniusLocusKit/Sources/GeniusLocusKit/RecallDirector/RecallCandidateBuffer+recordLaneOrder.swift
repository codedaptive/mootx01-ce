import LocusKit

extension RecallCandidateBuffer {
    /// Record one lane's order over the buffer from a per-id score (higher
    /// first, ties by id ascending): rank 1 for the best
    /// scored slot, 0 for slots without a score. The span and cross stages
    /// use it for their `laneRankKeys` entries.
    mutating func recordLaneOrder(_ lane: String, scores: [Float]) {
        var ranks = Array(repeating: 0, count: count)
        let scored = (0..<count).filter { !scores[$0].isNaN }
            .sorted { a, b in
                if scores[a] != scores[b] { return scores[a] > scores[b] }
                return ids[a] < ids[b]
            }
        for (position, idx) in scored.enumerated() { ranks[idx] = position + 1 }
        laneRank[lane] = ranks
    }
}
