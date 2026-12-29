// PortableKernel-NEON.swift
//
// NeonKernel: a Hamming-class kernel over SIMD32<UInt8>, written with
// Swift's `import simd` (no intrinsics). The Hamming inner loop works at
// the byte-vector level rather than the four-u64 level (SIMD4<UInt64>).
//
// This file makes no speed claim. Correctness is checked by bit identity
// against ScalarKernel.
//
// `import simd` is unconditional in this file, so this file compiles only
// where the simd module exists. PortableKernel.kernel(of: .neon) returns
// NeonKernel without a guard.
//
// Conformance: every method must produce byte-identical output to
// ScalarKernel. The canonical vectors live in
// docs/validation/substrate_math_performance/.

import Foundation
import simd
import SubstrateTypes

/// Hamming-class kernel. Specializes hammingDistance256, hammingDistanceBatch,
/// and hammingTopK on the byte-vector form. OR-reduce ORs all fingerprints in
/// a cohort into one accumulator, block by block. SimHash delegates to
/// `SimHash.fingerprint`.
public struct NeonKernel: SubstrateKernel {

    public init() {}

    public var kind: KernelKind { .neon }

    // ----- popcount64

    @inlinable
    public func popcount64(_ x: UInt64) -> Int {
        return x.nonzeroBitCount
    }

    // ----- Hamming via SIMD32<UInt8> XOR + per-byte popcount + horizontal sum

    /// Pack a Fingerprint256 into SIMD32<UInt8> by reading its 32 bytes in
    /// memory order. The XOR-popcount result does not depend on byte order.
    @inline(__always)
    static func toBytes(_ fp: Fingerprint256) -> SIMD32<UInt8> {
        var local = fp
        return withUnsafeBytes(of: &local) { raw -> SIMD32<UInt8> in
            // Fingerprint256 is stored at UInt64 alignment (8 bytes), so the
            // 32 bytes are not 16-byte aligned. `loadUnaligned` reads them
            // as-is and does not require the alignment an aligned load needs.
            return raw.loadUnaligned(as: SIMD32<UInt8>.self)
        }
    }

    /// Per-byte popcount over the 32 UInt8 lanes: one `nonzeroBitCount`
    /// call per lane, written as a loop.
    @inline(__always)
    static func popcountBytes(_ v: SIMD32<UInt8>) -> SIMD32<UInt8> {
        var out = SIMD32<UInt8>()
        for i in 0..<32 { out[i] = UInt8(v[i].nonzeroBitCount) }
        return out
    }

    /// Horizontal sum of the 32 byte lanes, as an Int. The lanes are widened
    /// to UInt16 before the sum. A UInt8 sum wraps modulo 256, so a distance
    /// of 256 (every lane 8) would read back as 0. The widened sum is at most
    /// 32 * 8 = 256, which cannot wrap in UInt16.
    @inline(__always)
    static func horizontalSum(_ lanes: SIMD32<UInt8>) -> Int {
        let wide = SIMD32<UInt16>(truncatingIfNeeded: lanes)
        return Int(wide.wrappedSum())
    }

    /// Hamming distance via byte-level SIMD. XOR two fingerprints at the
    /// SIMD32<UInt8> level, per-byte popcount via lane-wise nonzeroBitCount
    /// on UInt8 (32 scalar calls), then horizontal sum via `horizontalSum`
    /// (widened to UInt16, so the result is exact up to 256).
    public func hammingDistance256(_ a: Fingerprint256, _ b: Fingerprint256) -> Int {
        let ab = NeonKernel.toBytes(a)
        let bb = NeonKernel.toBytes(b)
        let xb = ab ^ bb
        return NeonKernel.horizontalSum(NeonKernel.popcountBytes(xb))
    }

    /// Batched Hamming distance. Probe vector stays live across
    /// the loop; each candidate is loaded per iteration.
    public func hammingDistanceBatch(probe: Fingerprint256,
                                     candidates: [Fingerprint256]) -> [Int] {
        let pb = NeonKernel.toBytes(probe)
        var out = [Int]()
        out.reserveCapacity(candidates.count)
        for cand in candidates {
            let cb = NeonKernel.toBytes(cand)
            let xb = pb ^ cb
            out.append(NeonKernel.horizontalSum(NeonKernel.popcountBytes(xb)))
        }
        return out
    }

    // ----- orReduce256 / orReduceBatch are implemented directly
    //       below. simhashCompute delegates to SimHash.fingerprint
    //       in SubstrateTypes.

    public func orReduce256(_ fingerprints: [Fingerprint256]) -> Fingerprint256 {
        var acc = Fingerprint256.zero
        for fp in fingerprints {
            acc = Fingerprint256(
                block0: acc.block0 | fp.block0,
                block1: acc.block1 | fp.block1,
                block2: acc.block2 | fp.block2,
                block3: acc.block3 | fp.block3)
        }
        return acc
    }

    public func orReduceBatch(batches: [[Fingerprint256]]) -> [Fingerprint256] {
        return batches.map { orReduce256($0) }
    }

    public func simhashCompute(subhashes: [UInt64],
                               families: [HyperplaneFamily]) -> Fingerprint256 {
        return SimHash.fingerprint(fromSubhashes: subhashes, hyperplanes: families)
    }
}
