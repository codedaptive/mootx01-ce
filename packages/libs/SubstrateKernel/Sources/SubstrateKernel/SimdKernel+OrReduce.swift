// SimdKernel+OrReduce.swift: SimdKernel's OR-reduce, single and batched.

import simd
import SubstrateTypes

extension SimdKernel {
    // MARK: - OR-reduce via SIMD4<UInt64> |=

    /// OR-reduce a cohort of fingerprints via SIMD4<UInt64>.
    ///
    /// The accumulator is a single SIMD4 value updated in place, so
    /// the loop does not allocate. Lowering to `ldp` + `orr.16b` on
    /// Apple Silicon is expected, not verified here.
    ///
    /// For an empty cohort, returns Fingerprint256.zero (the
    /// OR identity), matching ScalarKernel semantics.
    public func orReduce256(_ fingerprints: [Fingerprint256]) -> Fingerprint256 {
        var acc: SIMD4<UInt64> = .zero
        for fp in fingerprints {
            acc |= SIMD4<UInt64>(fp.block0, fp.block1, fp.block2, fp.block3)
        }
        return Fingerprint256(
            block0: acc[0], block1: acc[1], block2: acc[2], block3: acc[3])
    }

    /// Batched OR-reduce. Each cohort produces one reduced
    /// fingerprint. Order-preserving: output[i] is the reduction
    /// of batches[i].
    ///
    /// The override accumulates each cohort inline and reserves the
    /// output array once. The protocol default is
    /// `batches.map { orReduce256($0) }`; the two produce identical
    /// output, and the speed difference has not been measured.
    public func orReduceBatch(batches: [[Fingerprint256]]) -> [Fingerprint256] {
        var out = [Fingerprint256]()
        out.reserveCapacity(batches.count)
        for cohort in batches {
            var acc: SIMD4<UInt64> = .zero
            for fp in cohort {
                acc |= SIMD4<UInt64>(fp.block0, fp.block1, fp.block2, fp.block3)
            }
            out.append(Fingerprint256(
                block0: acc[0], block1: acc[1], block2: acc[2], block3: acc[3]))
        }
        return out
    }
}
