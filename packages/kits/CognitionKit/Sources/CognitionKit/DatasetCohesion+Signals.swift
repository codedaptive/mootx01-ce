import Foundation

extension DatasetCohesion {

    // MARK: - Per-column signal factory

    /// Construct the anomaly-signal closure for a single column.
    ///
    /// The column kind is taken from the first non-null value. Later non-null
    /// values are assumed to match it. An all-null column returns a zero-signal
    /// closure.
    static func makeAnomalySignal(
        for columnValues: [DatasetColumnValue]
    ) -> (DatasetColumnValue) -> Double {
        let nonNull = columnValues.filter { if case .null = $0 { return false } else { return true } }
        guard !nonNull.isEmpty else {
            return { _ in 0.0 }
        }

        switch nonNull[0] {
        case .numeric:
            let values: [Double] = nonNull.compactMap {
                if case .numeric(let d) = $0 { return d } else { return nil }
            }
            return makeRobustZScoreSignal(values: values)

        case .categorical:
            let values: [String] = nonNull.compactMap {
                if case .categorical(let s) = $0 { return s } else { return nil }
            }
            return makeCategoricalRaritySignal(values: values)

        case .null:
            // Unreachable: nonNull[0] is non-null. Swift needs the case for an exhaustive switch.
            return { _ in 0.0 }
        }
    }

    // MARK: - Private: numeric signal (robust z-score)

    /// Build a robust z-score anomaly signal closure for a numeric column.
    ///
    /// anomaly_signal(x) = |x - median| / (1.4826 × MAD)
    ///
    /// When scaledMAD = 0 (constant column), the closure returns 0.0 for every
    /// input. The column offers no discrimination between rows.
    private static func makeRobustZScoreSignal(values: [Double]) -> (DatasetColumnValue) -> Double {
        let med = median(values)
        let deviations = values.map { abs($0 - med) }
        let mad = median(deviations)

        // 1 / Φ⁻¹(0.75) ≈ 1.4826. Makes scaled MAD a consistent estimator of σ under a normal distribution.
        let madScale = 1.4826
        let scaledMAD = madScale * mad

        if scaledMAD == 0.0 {
            return { _ in 0.0 }
        }

        return { value -> Double in
            guard case .numeric(let v) = value else { return 0.0 }
            // Magnitude only: the signal does not report direction.
            return abs(v - med) / scaledMAD
        }
    }

    // MARK: - Private: categorical signal (information-theoretic rarity)

    /// Build a categorical rarity signal closure.
    ///
    /// rarity(v) = -log₂(count(v) / total_non_null)
    ///
    /// Rare values score high. The uniform baseline is log₂(distinct_count).
    /// The signal is the self-information of the value under the column's
    /// empirical distribution.
    ///
    /// Null values and values absent from the statistics return 0.0.
    private static func makeCategoricalRaritySignal(values: [String]) -> (DatasetColumnValue) -> Double {
        let total = Double(values.count)
        var freq: [String: Int] = [:]
        for v in values { freq[v, default: 0] += 1 }

        return { value -> Double in
            guard case .categorical(let s) = value else { return 0.0 }
            guard let count = freq[s] else {
                // Unseen value (for example, beyond scanCap). Treated as non-anomalous, not infinitely anomalous.
                return 0.0
            }
            let p = Double(count) / total
            return -log2(p)
        }
    }

    // MARK: - Private: median

    /// Compute the median of a non-empty array of doubles.
    ///
    /// Even length: mean of the two middle values. Odd length: the middle value.
    /// The array is sorted internally; the caller's array is unchanged.
    private static func median(_ values: [Double]) -> Double {
        let sorted = values.sorted()
        let n = sorted.count
        if n % 2 == 0 {
            return (sorted[n / 2 - 1] + sorted[n / 2]) / 2.0
        } else {
            return sorted[n / 2]
        }
    }
}
