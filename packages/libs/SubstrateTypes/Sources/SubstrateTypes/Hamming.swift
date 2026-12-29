// Hamming.swift
//
// Hamming distance over Fingerprint256 per cookbook § 8.2.
//
// Hamming distance is the substrate's primary structural-
// similarity primitive. For two 256-bit fingerprints A and B,
// the distance is the number of bit positions where they differ.
// Implemented as XOR followed by popcount, summed across blocks.
//
// Per-block Hamming answers a more targeted question: limiting
// the distance to specific blocks (the `blocks` parameter) gives
// distance over just the bitmap aspect, just the lattice aspect,
// or any subset. This is what `recall_partial_match` (cookbook
// § 11.10) exploits.

import Foundation

/// Explicit-namespace alias for `Hamming`; the canonical implementation
/// is `Hamming.distance(_:_:)`.
public typealias HammingDistance = Hamming

/// Hamming distance and similarity over `Fingerprint256`. Stateless namespace.
public enum Hamming {

    /// Hamming distance between two 256-bit fingerprints. Default
    /// uses all four blocks (full 256-bit distance). Restrict via
    /// `blocks` for per-aspect distance.
    ///
    /// Returns an integer in [0, 64 * popcount(blocks.rawValue & 0x0F)].
    /// For the full fingerprint that's [0, 256]. Bits 4–7 are ignored.
    ///
    /// `blocks` is a `BlockMask` (an OptionSet over `UInt8`), so the
    /// selection costs no allocation and each `contains` check is branchless.
    @inlinable
    public static func distance(_ a: Fingerprint256,
                                _ b: Fingerprint256,
                                blocks: BlockMask = .all) -> Int {
        // Only the four fingerprint blocks contribute, including on the fast path.
        let blocks = BlockMask(rawValue: blocks.rawValue & 0x0F)
        // Full-blocks fast path — the common case.
        if blocks == .all {
            return a.zip4(b, ^).popcount()
        }
        var d: Int = 0
        if blocks.contains(.block0) { d &+= (a.block0 ^ b.block0).nonzeroBitCount }
        if blocks.contains(.block1) { d &+= (a.block1 ^ b.block1).nonzeroBitCount }
        if blocks.contains(.block2) { d &+= (a.block2 ^ b.block2).nonzeroBitCount }
        if blocks.contains(.block3) { d &+= (a.block3 ^ b.block3).nonzeroBitCount }
        return d
    }

    /// Hamming similarity in [0, 1]. 1.0 = identical, 0.0 =
    /// maximally distant. Defined as 1 - (distance / max).
    /// Bits 4–7 are ignored. Returns 1.0 when no defined block is selected,
    /// because the denominator is zero.
    /// This differs from `Jaccard.similarity`, which returns 0.0 for empty input.
    public static func similarity(_ a: Fingerprint256,
                                   _ b: Fingerprint256,
                                   blocks: BlockMask = .all) -> Double {
        // Undefined selector bits must not inflate the maximum distance.
        let blocks = BlockMask(rawValue: blocks.rawValue & 0x0F)
        let max = 64 * blocks.blockCount
        guard max > 0 else { return 1.0 }
        return 1.0 - Double(distance(a, b, blocks: blocks)) / Double(max)
    }
}

// MARK: - Performance notes
//
// On Apple Silicon, the natural implementation is the loop above
// — four 64-bit XORs and four popcount instructions per pair.
// The figures here are estimates, not recorded measurements: about 5 ns
// per pair on M-series cores. For top-K search over 1M rows the bottleneck
// is memory bandwidth (1M × 32 bytes = 32 MB), so at an assumed 60 GB/s the
// scan takes about 500 µs. That is the cookbook § 17.5 bandwidth floor for
// the scan; the § 17.1 budget is 100 µs and § 17.6.2 gives the reconciliation.
//
// The kernel layer is SubstrateKernel's `PortableKernel`. Backend selection
// is specified in SUBSTRATEKERNEL_SPEC § 5.3.
// The scalar reference here is the authoritative source: every
// backend MUST produce the same integer output for every input pair.

// MARK: - Test vectors (illustrative)
//
//   distance(.zero, .zero)                                          = 0
//   distance(.zero, Fingerprint256(block0: 1, block1: 0, block2: 0, block3: 0)) = 1
//   distance(.zero, Fingerprint256(block0: ~0, block1: ~0, block2: ~0, block3: ~0)) = 256
//   distance(a, b, blocks: .block0) ∈ [0, 64]
//   similarity(a, a)                                                = 1.0
