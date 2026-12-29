// CountVector256+Reads.swift

import Foundation

extension CountVector256 {
    // MARK: - Reads

    /// The majority-vote engram. Bit `j` is set if and only if a
    /// strict majority of members have it set, `2 * c_j > n`. The
    /// strict inequality matches the proof's indicator `1[c_j/n > 0.5]`:
    /// an exact tie at half does not set the bit. This tie convention
    /// is part of the contract and is the same for every kernel backend.
    ///
    /// An empty vector (`n == 0`) yields the zero fingerprint, since no
    /// bit can clear `2 * 0 > 0`.
    public func majorityVote() -> Fingerprint256 {
        let threshold = UInt64(n)
        var fp = Fingerprint256.zero
        for j in 0..<256 where UInt64(counts[j]) &* 2 > threshold {
            fp = fp.with(bit: j, set: true)
        }
        return fp
    }

    /// The normalized profile, `p_j = c_j / n`, the probability a
    /// random member lights bit `j`. Returns 256 values in `[0, 1]`.
    /// An empty vector (`n == 0`) yields all zeros: with no members,
    /// no bit is ever lit. This read is not stored; it is recomputed
    /// when the Bernoulli or KL-drift views need it.
    public func profile() -> [Float] {
        guard n > 0 else { return [Float](repeating: 0, count: 256) }
        let denom = Float(n)
        return counts.map { Float($0) / denom }
    }
}
