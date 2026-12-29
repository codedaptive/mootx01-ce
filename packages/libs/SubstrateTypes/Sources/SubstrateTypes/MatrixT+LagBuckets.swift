// MatrixT+LagBuckets.swift

import Foundation

extension MatrixT {
    /// The eight lag-bucket boundaries in minutes (lower bound
    /// for each bucket). Bucket k covers [edge[k], edge[k+1]) for
    /// k in 0..6, and bucket 7 covers [128, 256).
    public static let bucketEdgesMinutes: [Int] = [1, 2, 4, 8, 16, 32, 64, 128]

    /// Maximum time difference (exclusive) for any T update.
    /// Cookbook § 6.4: "row_b.capture_time - row_a.capture_time
    /// < 256 min."
    public static let maxLagMinutes: Int = 256

    /// Convert a time difference in minutes to a bucket index in
    /// 0..7. Returns nil for differences outside the supported
    /// range (≤ 0 or ≥ 256).
    public static func lagBucket(forMinutes minutes: Int) -> UInt8? {
        guard minutes >= 1 && minutes < maxLagMinutes else { return nil }
        // Find largest bucket where edge <= minutes.
        var b = 0
        for k in 0..<bucketEdgesMinutes.count {
            if bucketEdgesMinutes[k] <= minutes { b = k } else { break }
        }
        return UInt8(b)
    }
}
