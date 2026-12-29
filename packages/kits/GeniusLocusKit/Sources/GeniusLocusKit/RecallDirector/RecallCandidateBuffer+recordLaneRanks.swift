import LocusKit

extension RecallCandidateBuffer {
    /// Record each lane's 1-based positions from a per-id rank map (the same
    /// map `GLKRecallResult.laneRanks` reports): for every key in
    /// `laneRankKeys` present in `ranks`, the slot's rank or 0 when the lane
    /// did not list it. Call after every merge; slots merged later carry 0
    /// for lanes recorded earlier, so record once the buffer is complete.
    mutating func recordLaneRanks(_ ranks: [String: [String: Int]]) {
        var perLane: [String: [Int]] = [:]
        for (id, lanes) in ranks {
            guard let idx = idToIndex[id] else { continue }
            for (lane, rank) in lanes where Self.laneRankKeys.contains(lane) {
                if perLane[lane] == nil { perLane[lane] = Array(repeating: 0, count: count) }
                perLane[lane]![idx] = rank
            }
        }
        laneRank = perLane
    }
}
