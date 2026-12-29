extension FactFinderLoop {
    /// The peaks of each kind's first-wave scores (a missing score is 0.0):
    /// kinds in code-point order, positions in window order.
    public static func peaks(scores: [[String: Double]], parameters: FactFinderLoopParameters) -> [FactFinderLoopPeak] {
        kinds(scores).flatMap { kind in
            let values = scores.map { value(of: kind, in: $0) }
            return positions(values, parameters).map { FactFinderLoopPeak(kind: kind, window: $0, score: values[$0]) }
        }
    }

    /// `scores`' value for exactly `kind`'s scalars; 0.0 when it has none.
    /// At most one key is canonically equal to `kind`, so the dictionary's
    /// match is the only candidate.
    static func value(of kind: String, in scores: [String: Double]) -> Double {
        guard let index = scores.index(forKey: kind), scores[index].key.utf8.elementsEqual(kind.utf8) else { return 0.0 }
        return scores[index].value
    }

    /// The union of the scores' kinds, distinct by scalars, in code-point order.
    private static func kinds(_ scores: [[String: Double]]) -> [String] {
        var seen = Set<[UInt8]>(), kinds: [String] = []
        for key in scores.lazy.flatMap(\.keys) where seen.insert(Array(key.utf8)).inserted { kinds.append(key) }
        return kinds.sorted { $0.utf8.lexicographicallyPrecedes($1.utf8) }
    }

    /// The peak positions of one kind's sequence (handover "Peaks and shrink").
    /// zscore sums add left to right, as the lab's Python 3.11 `sum` does.
    private static func positions(_ values: [Double], _ parameters: FactFinderLoopParameters) -> [Int] {
        let maxima = localMaxima(values)
        switch parameters.peakMode {
        case .height:
            return maxima.filter { values[$0] >= parameters.peakHeight && prominence(values, $0) >= parameters.peakProminence - eps }
        case .zscore:
            let mean = values.reduce(0, +) / Double(values.count)
            let deviation = (values.reduce(0) { $0 + ($1 - mean) * ($1 - mean) } / Double(values.count)).squareRoot()
            return maxima.filter { deviation > 0 && (values[$0] - mean) / deviation >= parameters.peakZ - eps }
        }
    }

    /// Each maximal run of equal values above both existing neighbours, at
    /// the run's middle (rounded down); a missing neighbour counts as lower.
    private static func localMaxima(_ values: [Double]) -> [Int] {
        var maxima: [Int] = [], first = 0
        while first < values.count {
            var last = first
            while last + 1 < values.count, values[last + 1] == values[first] { last += 1 }
            if (first == 0 || values[first - 1] < values[first]) && (last == values.count - 1 || values[last + 1] < values[first]) {
                maxima.append((first + last) / 2)
            }
            first = last + 1
        }
        return maxima
    }

    /// The peak's height above the higher of its two bases, each side's
    /// lowest value before a strictly higher one; a side that never falls
    /// below the peak has no base, and with neither the prominence is 0.
    private static func prominence(_ values: [Double], _ peak: Int) -> Double {
        let height = values[peak]
        var left = height, right = height, index = peak
        while index > 0, values[index - 1] <= height { index -= 1; left = min(left, values[index]) }
        index = peak
        while index < values.count - 1, values[index + 1] <= height { index += 1; right = min(right, values[index]) }
        return [left, right].filter { $0 < height }.max().map { height - $0 } ?? 0.0
    }
}
