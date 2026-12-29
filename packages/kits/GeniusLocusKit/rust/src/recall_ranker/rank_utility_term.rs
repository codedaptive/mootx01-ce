// RankUtilityTerm: one lane's vote in the rank-utility formulas.

/// One lane's vote in the rank-utility formulas: its weight and the row's
/// rank utility under it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RankUtilityTerm {
    pub weight: f64,
    pub utility: f64,
}
