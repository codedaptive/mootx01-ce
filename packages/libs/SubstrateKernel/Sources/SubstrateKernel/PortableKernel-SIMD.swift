// PortableKernel-SIMD.swift
//
// SimdKernel: a kernel written with Swift's `import simd` over SIMD4<UInt64>.
// No intrinsics. Which instructions the compiler emits is the toolchain's
// choice. Comments below that name AArch64 instructions describe the
// expected lowering; no emitted code is checked in this package.
//
// Overrides (in this file and SimdKernel+*.swift): orReduce256, orReduceBatch,
// hammingDistance256, hammingDistanceBatch, hammingTopK, countFold256,
// simhashBlockBatch, simhashCompute, floatSimHashProjectBatch. simhashCompute
// delegates to `SimHash.fingerprint`. popcount64 is in SimdKernel+Popcount64.swift.
// floatSimHashProject is not overridden; floatSimHashProjectBatch falls back to
// the protocol default (SubstrateKernel+Defaults.swift) below `floatSimHashBatchCrossover` vectors.
//
// The file has no `#if` guard: it compiles wherever `import simd` resolves.
// kernelForCurrentPlatform() returns SimdKernel on arm64.
//
// Conformance: every method must produce byte-identical output to
// ScalarKernel for the same inputs. The canonical vectors live in
// docs/validation/substrate_math_performance/.
//
// The members that use the fileprivate `PackedFamily` and `simhashBlockSIMD` stay in this file.

import Foundation
import simd
import SubstrateTypes

/// SIMD-backed kernel over `SIMD4<UInt64>`. Overrides the ops listed in
/// the file header. The rest use the protocol defaults.
public struct SimdKernel: SubstrateKernel {

    public init() {}

    public var kind: KernelKind { .simd }

    // MARK: - simhashBlockBatch via vertical SIMD over hyperplanes

    /// Batched SimHash block: one family applied to N input
    /// vectors. The family is immutable once built, so this method
    /// builds a SoA/packed view of its 64 planes ONCE per batch and
    /// reuses it across every input. Per-input, the inner loop is
    /// vertical SIMD: 16 groups of 4 hyperplanes each, with
    /// SIMD4<UInt64> AND + lane-wise nonzeroBitCount + SIMD4<UInt32>
    /// accumulator.
    ///
    /// The default protocol impl loops over inputs calling
    /// SimHash.block. This override evaluates four planes per SIMD
    /// step at the cost of one packed-family construction. The speedup
    /// is not measured in this package; SUBSTRATEKERNEL_SPEC § 5.4
    /// gives the expected range.
    ///
    /// Conformance: produces byte-identical output to ScalarKernel.
    public func simhashBlockBatch(inputs: [[UInt64]],
                                  family: HyperplaneFamily) -> [UInt64] {
        // One-time packed layout for this family. Cost is
        // 16 groups × wordCount × 2 SIMD4<UInt64> writes (positive and
        // negative masks); amortized across N inputs.
        let packed = SimdKernel.PackedFamily(family: family)
        var out = [UInt64]()
        out.reserveCapacity(inputs.count)
        for input in inputs {
            out.append(SimdKernel.simhashBlockSIMD(input: input, packed: packed))
        }
        return out
    }

    /// Packed SoA layout of one HyperplaneFamily for SIMD
    /// evaluation. Stores the 64 hyperplane positive/negative
    /// masks as 16 groups of 4 lanes each. Per-(group, word)
    /// access is a single SIMD4<UInt64> load instead of four
    /// separate array indirections.
    fileprivate struct PackedFamily {
        let positive: [SIMD4<UInt64>]   // 16 groups × wordCount entries
        let negative: [SIMD4<UInt64>]
        let wordCount: Int

        init(family: HyperplaneFamily) {
            precondition(family.planes.count == 64,
                         "PackedFamily requires exactly 64 planes")
            let wc = family.planes[0].positiveMask.count
            var pos = [SIMD4<UInt64>]()
            var neg = [SIMD4<UInt64>]()
            pos.reserveCapacity(16 * wc)
            neg.reserveCapacity(16 * wc)
            for g in 0..<16 {
                let p0 = family.planes[4*g + 0]
                let p1 = family.planes[4*g + 1]
                let p2 = family.planes[4*g + 2]
                let p3 = family.planes[4*g + 3]
                for i in 0..<wc {
                    pos.append(SIMD4<UInt64>(
                        p0.positiveMask[i],
                        p1.positiveMask[i],
                        p2.positiveMask[i],
                        p3.positiveMask[i]))
                    neg.append(SIMD4<UInt64>(
                        p0.negativeMask[i],
                        p1.negativeMask[i],
                        p2.negativeMask[i],
                        p3.negativeMask[i]))
                }
            }
            self.positive = pos
            self.negative = neg
            self.wordCount = wc
        }
    }

    /// Compute one 64-bit SimHash block via vertical SIMD over
    /// the packed family. Inner loop processes 4 hyperplanes per
    /// SIMD iteration; outer loop covers 16 groups for 64 total.
    /// Final per-lane comparison + bit-set assembles the result.
    @inline(__always)
    fileprivate static func simhashBlockSIMD(input: [UInt64],
                                             packed: PackedFamily) -> UInt64 {
        precondition(input.count == packed.wordCount,
                     "input must match family word count")
        var result: UInt64 = 0
        for g in 0..<16 {
            var pos4 = SIMD4<UInt32>.zero
            var neg4 = SIMD4<UInt32>.zero
            for i in 0..<packed.wordCount {
                let v_i = SIMD4<UInt64>(repeating: input[i])
                let idx = g * packed.wordCount + i
                let posAnd = v_i & packed.positive[idx]
                let negAnd = v_i & packed.negative[idx]
                pos4 &+= SIMD4<UInt32>(
                    UInt32(posAnd[0].nonzeroBitCount),
                    UInt32(posAnd[1].nonzeroBitCount),
                    UInt32(posAnd[2].nonzeroBitCount),
                    UInt32(posAnd[3].nonzeroBitCount))
                neg4 &+= SIMD4<UInt32>(
                    UInt32(negAnd[0].nonzeroBitCount),
                    UInt32(negAnd[1].nonzeroBitCount),
                    UInt32(negAnd[2].nonzeroBitCount),
                    UInt32(negAnd[3].nonzeroBitCount))
            }
            // Lane-wise sign comparison + bit-set. Matches the scalar
            // reference: strict greater-than, so ties resolve to false.
            let base = 4 * g
            if pos4[0] > neg4[0] { result |= UInt64(1) << (base + 0) }
            if pos4[1] > neg4[1] { result |= UInt64(1) << (base + 1) }
            if pos4[2] > neg4[2] { result |= UInt64(1) << (base + 2) }
            if pos4[3] > neg4[3] { result |= UInt64(1) << (base + 3) }
        }
        return result
    }
}
