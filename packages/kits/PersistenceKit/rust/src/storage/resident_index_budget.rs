//! `ResidentIndexBudget`: the cap of the process-wide resident memory ledger.

/// The cap of the process-wide `ResidentMemoryLedger` (PERSISTENCEKIT_SPEC
/// I-22a): how much heap every store that charges the ledger may hold between
/// them, across every estate the process has mounted. There is no per-estate
/// cap. `ResidentMemoryLedger::new` and `configure` resolve it with
/// `ceiling_bytes`.
///
/// # Default — `SystemFraction(0.25)`
///
/// The resident indexes are one of several claimants on the same RAM: the
/// SQLite page cache, the binary-lane resident array, the embedding
/// provider's weights, and the host app (GUI or daemon). A quarter of
/// physical memory is the largest share one subsystem cache may claim while
/// the process stays healthy. `ResidentMemoryLedger::shared()` starts at it.
///
/// # When physical memory cannot be detected
///
/// If `physical_memory_bytes()` returns `None` the budget resolves to **no
/// cap** rather than a guessed constant. An undetectable platform must not
/// refuse every charge, and so send every float-lane query to the slow
/// table-scan path, when the operator has no way to override a guess.
#[derive(Debug, Clone, PartialEq)]
pub enum ResidentIndexBudget {
    /// Ceiling derived from a fraction of detected physical RAM.
    /// The **default is 0.25** (25 % of physical memory).
    SystemFraction(f64),
    /// Explicit absolute ceiling in bytes.
    Bytes(u64),
    /// No cap: the ledger admits every charge. Available as an explicit
    /// opt-out (e.g. `MOOTX01_RESIDENCY=ram:unbounded`).
    Unbounded,
}

impl Default for ResidentIndexBudget {
    fn default() -> Self {
        // 25 % of physical RAM: the largest fraction one subsystem cache may
        // claim while the process stays healthy.
        Self::SystemFraction(0.25)
    }
}

impl ResidentIndexBudget {
    /// Resolve to an optional byte ceiling given the detected physical RAM.
    ///
    /// Returns `None` when the budget is `Unbounded` OR when
    /// `physical_ram` is `None` (undetectable platform). A `None` result
    /// means no cap is applied — the ledger must not refuse every charge on
    /// an undetectable platform.
    pub fn ceiling_bytes(&self, physical_ram: Option<u64>) -> Option<u64> {
        match self {
            Self::Unbounded => None,
            Self::Bytes(n) => Some(*n),
            Self::SystemFraction(frac) => {
                let ram = physical_ram?;
                if ram == 0 {
                    // Zero can appear when detection fails silently; treat as
                    // undetectable rather than computing a zero ceiling.
                    return None;
                }
                // Clamp the fraction to (0, 1] to guard against misconfiguration. Without
                // this a negative or greater-than-one fraction would change admission
                // decisions, and the cross-port agreement contract requires both ports to
                // admit identically.
                let clamped = frac.max(1e-9).min(1.0);
                // `as u64` on f64 saturates in Rust rather than wrapping or
                // trapping, so an out-of-range product clamps to u64::MAX.
                Some((ram as f64 * clamped) as u64)
            }
        }
    }
}
