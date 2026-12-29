//! `cumulative_choose`: the integer binomial prefix sum behind the enumeration budget.

// ── Binomial prefix sum (integer-only, conformance-gated) ─────────────

/// Cumulative binomial coefficient Σ_{d=0..rho} C(n, d).
///
/// Used by the enumeration-budget guard to project the total flip-mask
/// count before committing to a new radius band. This is the dominant
/// term in E_band(rho) = Σ_{d=0..rho} C(sub_bits, d).
///
/// Implementation: iterative multiplication.
/// Uses saturating arithmetic: once the running value would overflow usize,
/// we saturate to usize::MAX — a saturating return still correctly triggers
/// the budget guard.
///
/// The function is integer-only (no floats) so results are bit-identical
/// across x86_64 and aarch64.
pub(crate) fn cumulative_choose(sub_bits: u32, rho: u32) -> usize {
    if sub_bits == 0 { return 0; }

    // C(n,0) = 1 for any n >= 0.
    let mut sum: usize = 1;
    let mut c:   usize = 1; // current C(sub_bits, d)
    let n = sub_bits as usize;

    for d in 1..=(rho as usize) {
        if d > n { break; } // C(n, d) = 0 for d > n
        // C(sub_bits, d) = C(sub_bits, d-1) * (sub_bits - d + 1) / d
        // Saturating multiply then divide.
        c = c.saturating_mul(n - d + 1) / d;
        sum = sum.saturating_add(c);
        // Once saturated, stop — the budget guard will fire.
        if sum == usize::MAX { return usize::MAX; }
    }
    sum
}
