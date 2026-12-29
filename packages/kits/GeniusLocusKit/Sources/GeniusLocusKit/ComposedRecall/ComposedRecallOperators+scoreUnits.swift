extension ComposedRecallOperators {
    // MARK: score aggregation

    /// Write the `signal` column on every unit: each member's value from
    /// `memberScores` (keyed by drawer id; a member absent from it scores
    /// 0), aggregated by `aggregate` in member order. Keys compare
    /// case-insensitively; two keys that differ only by case take the
    /// greater value. The units keep their order and every other column.
    public static func scoreUnits(
        _ units: [ComposedUnit], signal: ScoreSignal, memberScores: [String: Double],
        aggregate: ScoreAggregate
    ) -> [ComposedUnit] {
        var lowered: [String: Double] = [:]
        for (id, value) in memberScores {
            let key = id.lowercased()
            lowered[key] = Swift.max(lowered[key] ?? -.infinity, value)
        }
        return units.map { unit in
            var unit = unit
            let values = unit.members.map { lowered[$0.id.lowercased()] ?? 0 }
            let score: Double
            switch aggregate {
            case .max:
                score = values.max() ?? 0
            case .sum:
                score = values.reduce(0, +)
            case .mean:
                score = values.isEmpty ? 0 : values.reduce(0, +) / Double(values.count)
            }
            unit.scores[signal.rawValue] = score
            return unit
        }
    }
}
