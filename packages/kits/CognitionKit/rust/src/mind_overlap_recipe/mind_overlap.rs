/// Privacy-preserving overlap of two estates. `overlap` in `[0,1]`: 1 =
/// convergent (organized into the same fingerprint space), → 0 = divergent.
#[derive(Debug, Clone, PartialEq)]
pub struct MindOverlap {
    pub overlap: f64,
    /// Whether each estate met the k-anonymity floor (>= k recalled drawers).
    /// Exact per-estate drawer counts are deliberately NOT exposed — only this
    /// coarse sufficiency signal — so no per-estate structure crosses the recipe
    /// boundary alongside the DP-noised `overlap`. `false` on either side forces
    /// `overlap` to 0 (which distinguishes insufficient data from a genuine
    /// divergent 0).
    pub a_sufficient: bool,
    pub b_sufficient: bool,
}
