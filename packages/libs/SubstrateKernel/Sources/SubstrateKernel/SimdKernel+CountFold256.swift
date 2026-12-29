// SimdKernel+CountFold256.swift: SimdKernel's bit-sliced count-fold.

import simd
import SubstrateTypes

extension SimdKernel {
    // MARK: - Count-fold via a bit-sliced carry-save vertical counter

    /// Count-fold a cohort into a `CountVector256`. The vectorized
    /// shape is a bit-sliced vertical counter (the Harley-Seal idea
    /// applied per column): `planes[b]` is a 256-bit value holding
    /// bit `b` of every column's running count, carried in
    /// `SIMD4<UInt64>` lanes. Each fingerprint is a 0-or-1-per-column
    /// vector, and folding it in is a ripple-carry add across the
    /// planes: the sum bit is `plane XOR carry`, the carry out is
    /// `plane AND carry`. A fold ripples only as far as its carry chain:
    /// the loop visits planes until every lane's carry is zero, so the
    /// per-fingerprint cost is one XOR and one AND per plane visited,
    /// not the reference's set-bit-by-set-bit walk. The per-column counts
    /// are read out of the bit-sliced planes once at the end.
    ///
    /// Conformance: produces a `CountVector256` byte-identical to
    /// `ScalarKernel.countFold256` (equivalently the
    /// `CountVector256.fold` reference), gated by the kernel
    /// conformance test. The OR-reduce above is the degenerate case
    /// of this fold where the counter saturates at a single plane.
    public func countFold256(_ fingerprints: [Fingerprint256]) -> CountVector256 {
        if fingerprints.isEmpty { return CountVector256() }

        // Bit-sliced running counter. `planes[b]` carries bit b of the
        // per-column count; the plane count grows as the maximum
        // column count needs more bits (ceil(log2(n+1)) planes).
        var planes: [SIMD4<UInt64>] = []
        let zero = SIMD4<UInt64>.zero

        for fp in fingerprints {
            var carry = SIMD4<UInt64>(fp.block0, fp.block1, fp.block2, fp.block3)
            var b = 0
            while carry != zero {
                if b == planes.count {
                    planes.append(carry)
                    break
                }
                let plane = planes[b]
                planes[b] = plane ^ carry      // sum bit at this weight
                carry = plane & carry          // carry to the next weight
                b += 1
            }
        }

        // Read per-column counts out of the bit-sliced planes: column
        // j's count is the sum over planes of bit_b(j) << b.
        var counts = [UInt32](repeating: 0, count: 256)
        for b in 0..<planes.count {
            let plane = planes[b]
            let weight = UInt32(1) << UInt32(b)
            for lane in 0..<4 {
                var word = plane[lane]
                let base = lane * 64
                while word != 0 {
                    let bit = word.trailingZeroBitCount
                    counts[base + bit] &+= weight
                    word &= word &- 1
                }
            }
        }
        return CountVector256(counts: counts, n: UInt32(fingerprints.count))
    }
}
