// riIndexVector.swift
//
// The Random Indexing index vector of one term (provider:
// RandomIndexingProvider.swift).
//
// ## Index vector generation (precise PRNG call sequence)
//
// For term T (lowercased), seed = FNV.hash64(T).
// rng = SplitMix64(seed).
// Emit exactly 2*K PRNG draws in interleaved (position, sign) pairs:
//   for i in 0..<K:
//     pos  = rng.next() % D      → position in [0, D)
//     sign = (rng.next() & 1) == 1 ? +1.0 : -1.0
//   write (pos, sign) into the dense vector; if pos collides the
//   last sign wins. Total draws: 2*K = 20. No platform RNG; no
//   rejection loop; call count is constant so cross-port PRNG
//   sequences are always identical.
//
import Foundation
import SubstrateTypes
import SubstrateKernel
import SubstrateML

/// Generate the sparse ternary index vector for a single term.
///
/// The index vector is deterministic: identical output for the same
/// term across all runs, all processes, and both language ports.
///
/// Algorithm:
///  1. seed  = FNV.hash64(term.lowercased())
///  2. rng   = SplitMix64(seed)
///  3. For i in 0..<K: pos = next() % D, sign = (next() & 1) == 1 ? +1 : -1
///     Write into the D-dimensional float vector (collision = last sign wins).
///
/// The 2K draw sequence is fixed and MUST be identical in the Rust port.
/// Using modulo for positions introduces a small bias for non-power-of-two D,
/// but since D=2048=2^11, modulo is exact (no bias: D divides 2^64 cleanly
/// because D is itself a power of two; every position is equally probable).
public func riIndexVector(term: String) -> [Float] {
    riIndexVector(term: term, dimensions: riDimension)
}

/// Dimension-specific RI generation retains the same draw sequence. The 512
/// profile computes positions in its own space; it never slices a 2048 vector.
func riIndexVector(term: String, dimensions: Int) -> [Float] {
    let seed = FNV.hash64(term.lowercased())
    var rng = SplitMix64(seed: seed)
    var vec = [Float](repeating: 0, count: dimensions)
    for _ in 0..<riNonzeros {
        // Draw 1: position in [0, D). Both profiles use power-of-two D.
        let pos = Int(rng.next() % UInt64(dimensions))
        // Draw 2: sign. Low bit of PRNG output, same rule in Rust.
        let sign: Float = (rng.next() & 1) == 1 ? 1.0 : -1.0
        // Collision: last sign wins (deterministic, no rejection loop
        // needed, call count stays exactly 2*K = 20 per term).
        vec[pos] = sign
    }
    return vec
}
