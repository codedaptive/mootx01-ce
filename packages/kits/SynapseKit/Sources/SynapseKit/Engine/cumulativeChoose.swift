import Foundation

// MARK: - Binomial prefix sum (integer-only)

/// Cumulative binomial coefficient Σ_{d=0..rho} C(n, d).
///
/// Used by the enumeration-budget guard to project the total flip-mask
/// count before committing to a new radius band. This is the dominant
/// term in E_band(rho) = Σ_{d=0..rho} C(sub_bits, d) from the decision memo.
///
/// Implementation: iterative multiplication avoids factorial overflow on
/// typical values (sub_bits ∈ {8,16,32,64}, rho bounded by sub_bits).
/// For sub_bits=64 and rho=32 the individual C(64,d) terms fit in Int64
/// up to about d=20 before the intermediate product would overflow Int.
/// We cap the running sum at Int.max to avoid overflow — a saturating
/// return still correctly triggers the budget guard.
///
/// The function is integer-only (no floats), so results are bit-identical
/// on every platform.
internal func cumulativeChoose(subBits: Int, rho: Int) -> Int {
    guard subBits > 0 && rho >= 0 else { return 0 }

    // C(n,0) = 1 for any n ≥ 0.
    var sum = 1
    var c   = 1   // current C(subBits, d)
    var d   = 0

    while d < rho {
        d += 1
        if d > subBits { break } // C(n, d) = 0 for d > n
        // C(subBits, d) = C(subBits, d-1) * (subBits - d + 1) / d
        // Use overflow-safe arithmetic: if the intermediate value would
        // overflow Int, saturate to Int.max and stop — budget is exceeded.
        let (mul, didOverflow) = c.multipliedReportingOverflow(by: subBits - d + 1)
        if didOverflow {
            return Int.max
        }
        c = mul / d
        // Saturating add: Int.max means "budget definitely exceeded".
        let (newSum, sumOverflowed) = sum.addingReportingOverflow(c)
        if sumOverflowed {
            return Int.max
        }
        sum = newSum
    }
    return sum
}
