// CountVector256+Fold.swift

import Foundation

// MARK: - Reference fold

extension CountVector256 {
    /// Accumulate a slice of fingerprints into a single count-vector.
    /// This is the reference fold the kernel layer's `countFold256`
    /// dispatches to; performance backends may compute the same result
    /// by a vectorized vertical counter, gated against this reference.
    public static func fold(_ fingerprints: [Fingerprint256]) -> CountVector256 {
        var cv = CountVector256()
        for fp in fingerprints {
            cv.accumulate(fp)
        }
        return cv
    }
}
