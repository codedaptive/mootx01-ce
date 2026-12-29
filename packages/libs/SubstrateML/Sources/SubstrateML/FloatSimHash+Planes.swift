// FloatSimHash+Planes.swift
//
// The hyperplane set of `FloatSimHash` (FloatSimHash.swift).

import Foundation
import Synchronization
import SubstrateTypes
import SubstrateKernel

extension FloatSimHash {
    /// Materialize the ±1 hyperplane set this projection uses for `dim`, as a
    /// `FloatSimHashPlanes` for the SubstrateKernel dispatch op
    /// `floatSimHashProject(vector:planes:)` (SUBSTRATEKERNEL_SPEC § 5.4).
    ///
    /// The planes are generated in the SAME SplitMix64 draw order `project`
    /// consumes them — 256 hyperplanes outer, `dim` coordinates inner — so the
    /// kernel op fed these planes reproduces `project(vector:seed:)` bit for
    /// bit. A sign bit is set when the draw's low bit is 1, i.e. plane = +1.
    /// The kernel reads a set bit as +1 and a clear bit as -1.
    ///
    /// Deterministic and seed-immutable: callers cache the result per
    /// (seed, dim) and reuse it across every projection under that seed.
    public static func planes(seed: UInt64, dim: Int) -> FloatSimHashPlanes {
        precondition(dim >= 0, "dim must be non-negative")
        let total = 256 * dim
        var words = [UInt64](repeating: 0, count: (total + 63) / 64)
        var rng = SplitMix64(seed: seed)
        var bitIndex = 0
        for _ in 0..<256 {
            for _ in 0..<dim {
                let u = rng.next()
                if (u & 1) == 1 {
                    words[bitIndex >> 6] |= (UInt64(1) << UInt64(bitIndex & 63))
                }
                bitIndex += 1
            }
        }
        return FloatSimHashPlanes(dim: dim, signBits: words)
    }
}
