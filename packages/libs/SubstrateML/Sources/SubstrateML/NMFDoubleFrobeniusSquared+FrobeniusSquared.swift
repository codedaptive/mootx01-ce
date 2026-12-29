// NMFDoubleFrobeniusSquared+FrobeniusSquared.swift
//
// The convergence error of `NMFDoubleFrobeniusSquared` (NMFDoubleFrobeniusSquared.swift).

import Foundation

extension NMFDoubleFrobeniusSquared {
    /// Frobenius² reconstruction error `Σ (o_ij - (W·H)_ij)²`.
    ///
    /// This is the RAW Frobenius squared, not normalized by m·n and not
    /// square-rooted. It is the convergence criterion for this variant.
    /// `NMFAlternatingLeastSquares` uses `sqrt(Σ d² / (m·n))` (RMS) instead.
    static func frobeniusSquared(
        o: [Double], rows: Int, cols: Int,
        w: [Double], h: [Double], rank: Int
    ) -> Double {
        var err = 0.0
        for i in 0..<rows {
            for j in 0..<cols {
                var prod = 0.0
                for k in 0..<rank { prod += w[i * rank + k] * h[k * cols + j] }
                let d = o[i * cols + j] - prod
                err += d * d
            }
        }
        return err
    }
}
