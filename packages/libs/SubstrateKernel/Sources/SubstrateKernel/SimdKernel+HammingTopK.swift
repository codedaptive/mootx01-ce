// SimdKernel+HammingTopK.swift: SimdKernel's top-K Hamming-NN.

import simd
import SubstrateTypes

extension SimdKernel {
    /// Top-K Hamming-NN: a K-element sorted (distance, index) ladder kept
    /// during one scan of the candidates. Cost is O(N) distance work plus
    /// O(K) per ladder insertion.
    ///
    /// Tie-break contract (matches scalar): for equal distances,
    /// the candidate with smaller index wins. Since we scan in
    /// ascending index order, any earlier candidate with the same
    /// distance is already in the ladder, so the strict early-exit
    /// `d >= worst` correctly preserves the tie-break.
    public func hammingTopK(probe: Fingerprint256,
                            candidates: [Fingerprint256],
                            k: Int) -> [(index: Int, distance: Int)] {
        if k <= 0 || candidates.isEmpty { return [] }
        let n = candidates.count
        let effectiveK = Swift.min(k, n)

        let pv = SIMD4<UInt64>(probe.block0, probe.block1,
                               probe.block2, probe.block3)

        // Maintained ladder: parallel arrays of distance + index,
        // sorted ascending by distance. Initialize with sentinels
        // (Int.max distance) so the first K candidates always
        // insert. Parallel arrays beat tuple arrays for cache
        // behavior under tight inner loops.
        var topDist = [Int](repeating: Int.max, count: effectiveK)
        var topIdx  = [Int](repeating: -1,       count: effectiveK)

        // Local cached worst-in-ladder for fast early exit. Read
        // path is hot; writing only when the ladder updates.
        var worst = Int.max

        for idx in 0..<n {
            // SIMD Hamming distance. Expected to lower to eor.16b +
            // cnt.16b + horizontal sum on aarch64 (not verified here).
            let cv = SIMD4<UInt64>(
                candidates[idx].block0, candidates[idx].block1,
                candidates[idx].block2, candidates[idx].block3)
            let xv = pv ^ cv
            let d = xv[0].nonzeroBitCount + xv[1].nonzeroBitCount
                  + xv[2].nonzeroBitCount + xv[3].nonzeroBitCount

            // Early exit: equal distance with an already-present
            // (lower-index) candidate also bypasses ladder update,
            // since we process in ascending index order and the
            // tie-break favors the earlier candidate.
            if d >= worst { continue }

            // Find insertion position: rightmost pos in [0, K)
            // such that all topDist[i < pos] are <= d. Linear
            // scan beats binary search for K <= ~32 because the
            // branch predictor handles short loops well.
            var pos = effectiveK - 1
            while pos > 0 && topDist[pos - 1] > d {
                pos -= 1
            }

            // Shift entries [pos, K-2] one position right to
            // make room. The last entry (was at K-1) is
            // displaced and forgotten.
            var i = effectiveK - 1
            while i > pos {
                topDist[i] = topDist[i - 1]
                topIdx[i]  = topIdx[i - 1]
                i -= 1
            }
            topDist[pos] = d
            topIdx[pos]  = idx

            worst = topDist[effectiveK - 1]
        }

        // Output: drop unfilled sentinel entries (defensive
        // check; with the current logic, cannot happen because
        // effectiveK <= n and the first K candidates always
        // insert).
        var out: [(index: Int, distance: Int)] = []
        out.reserveCapacity(effectiveK)
        for i in 0..<effectiveK {
            if topDist[i] == Int.max { break }
            out.append((index: topIdx[i], distance: topDist[i]))
        }
        return out
    }
}
