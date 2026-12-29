// RecallRanker+evidenceBucket.swift — GeniusLocusKit

import Foundation

extension RecallRanker {
    /// The rank buckets of the `evidence` formula, closed ranges of 1-based
    /// rank; a rank past the last is bucket `evidenceUnrankedBucket − 1`, an
    /// unranked row (rank 0) is `evidenceUnrankedBucket`.
    static let evidenceBuckets: [ClosedRange<Int>] = [1...1, 2...3, 4...5, 6...10, 11...20, 21...50]
    static let evidenceUnrankedBucket = 7

    /// The `evidence` bucket index of a 1-based rank (0 = unranked).
    static func evidenceBucket(rank: Int) -> Int {
        guard rank > 0 else { return evidenceUnrankedBucket }
        for (index, range) in evidenceBuckets.enumerated() where range.contains(rank) { return index }
        return evidenceBuckets.count
    }
}
