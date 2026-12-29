// svd/jacobi_svd_jacobi_cs.rs
//
// The Jacobi rotation coefficients of `JacobiSvd`: `jacobi_cs`. Mirrors
// JacobiSVD+JacobiCS.swift.

use super::JacobiSvd;

impl JacobiSvd {
    /// Compute (c, s) for the Jacobi rotation that annihilates the
    /// off-diagonal entry of [[α, γ], [γ, β]].
    ///
    /// Expression tree is fixed (same ops, parenthesisation, sign convention for ζ ≥ 0).
    #[inline(always)]
    pub(super) fn jacobi_cs(alpha: f32, beta: f32, gamma: f32) -> (f32, f32) {
        let zeta: f32 = (beta - alpha) / (2.0 * gamma);
        // t = sign(zeta) / (|zeta| + sqrt(1 + zeta^2))
        let zeta_abs: f32 = if zeta < 0.0 { -zeta } else { zeta };
        let t_den: f32 = zeta_abs + (1.0 + zeta * zeta).sqrt();
        let t: f32 = if zeta >= 0.0 { 1.0 } else { -1.0 } / t_den;
        // c = 1 / sqrt(1 + t^2)
        let c: f32 = 1.0 / (1.0 + t * t).sqrt();
        let s: f32 = c * t;
        (c, s)
    }
}
