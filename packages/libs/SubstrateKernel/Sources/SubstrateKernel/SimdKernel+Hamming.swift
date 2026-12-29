// SimdKernel+Hamming.swift: SimdKernel's Hamming distance, single and batched.

import simd
import SubstrateTypes

extension SimdKernel {
    // MARK: - Hamming distance via SIMD4<UInt64> XOR + lane-wise popcount

    /// Hamming distance between two 256-bit fingerprints: XOR of the two
    /// `SIMD4<UInt64>` views, then `nonzeroBitCount` per lane, summed.
    ///
    /// The SIMD form is written explicitly rather than as four indexed scalar
    /// XORs, so the code does not depend on the compiler vectorizing an
    /// indexed loop.
    public func hammingDistance256(_ a: Fingerprint256, _ b: Fingerprint256) -> Int {
        let av = SIMD4<UInt64>(a.block0, a.block1, a.block2, a.block3)
        let bv = SIMD4<UInt64>(b.block0, b.block1, b.block2, b.block3)
        let xv = av ^ bv
        return xv[0].nonzeroBitCount
             + xv[1].nonzeroBitCount
             + xv[2].nonzeroBitCount
             + xv[3].nonzeroBitCount
    }

    /// Batched Hamming distance: one probe against N candidates.
    /// The probe is held in one SIMD4 value across the loop; each
    /// candidate streams through. The `out.reserveCapacity` avoids
    /// array reallocation across the batch.
    public func hammingDistanceBatch(probe: Fingerprint256,
                                     candidates: [Fingerprint256]) -> [Int] {
        let pv = SIMD4<UInt64>(probe.block0, probe.block1,
                               probe.block2, probe.block3)
        var out = [Int]()
        out.reserveCapacity(candidates.count)
        for cand in candidates {
            let cv = SIMD4<UInt64>(cand.block0, cand.block1,
                                   cand.block2, cand.block3)
            let xv = pv ^ cv
            out.append(xv[0].nonzeroBitCount + xv[1].nonzeroBitCount
                     + xv[2].nonzeroBitCount + xv[3].nonzeroBitCount)
        }
        return out
    }
}
