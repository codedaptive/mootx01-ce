use std::collections::BTreeMap;

/// One group's curves-mode parameters (the router config's `curves` object).
/// A group may carry none; the curves mode then refuses the config
/// (`FactRouterConfig::parse`). Swift: `FactRouterCurves`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FactRouterCurves {
    /// Variant → template → `L[byte]`, the curve's reliability q at that byte
    /// as `floor(-1024 * log2(1 - q) + 0.5)` (capped at 65535), non-decreasing
    /// in the byte.
    pub tables: BTreeMap<String, BTreeMap<String, Vec<u16>>>,
    /// A vote passes alone at `L >= k`; the trusted variant and an
    /// alternative agree at `L_t >= k_floor`, `L_a >= k_floor` and
    /// `L_t + L_a >= k` (`1 - (1 - q_t)(1 - q_a) >= target`).
    pub k: u32,
    pub k_floor: u32,
}
