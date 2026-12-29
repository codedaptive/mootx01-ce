// JacobiSVD+JacobiCS.swift
//
// The Jacobi rotation coefficients of `JacobiSVD` (JacobiSVD.swift).

import Foundation
import SubstrateKernel

extension JacobiSVD {
    /// Compute (c, s) for the Jacobi rotation that annihilates the
    /// off-diagonal entry of the 2×2 symmetric matrix
    ///   [[α, γ], [γ, β]].
    ///
    /// Formula (Golub & Van Loan §8.6.2, pinned by the conformance vectors):
    ///   ζ = (β − α) / (2 · γ)
    ///   t = sign(ζ) / (|ζ| + sqrt(1 + ζ²))    (t satisfies t² + 2ζt − 1 = 0)
    ///   c = 1 / sqrt(1 + t²)
    ///   s = c · t
    ///
    /// Compute in EXACTLY this expression order so the Float32 rounding is
    /// bit-identical. Parenthesisation is explicit below; do NOT refactor.
    @inline(__always)
    static func jacobiCS(alpha: Float, beta: Float, gamma: Float) -> (c: Float, s: Float) {
        // Written as two separate ops (subtraction, then division) so the
        // rounding order is fixed.
        let zeta: Float = (beta - alpha) / (2 * gamma)
        // t = sign(zeta) / (|zeta| + sqrt(1 + zeta^2))
        // sign(zeta): +1 if zeta >= 0, -1 otherwise.
        let zetaAbs: Float = zeta < 0 ? -zeta : zeta
        let tDen: Float = zetaAbs + (1 + zeta * zeta).squareRoot()
        let t: Float = (zeta >= 0 ? 1 : -1) / tDen
        // c = 1 / sqrt(1 + t^2)
        let c: Float = 1 / (1 + t * t).squareRoot()
        let s: Float = c * t
        return (c, s)
    }
}
