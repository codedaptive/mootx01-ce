// CrossScope: how much of the pool the cross column scores.

/// How much of the pool the cross column scores; ordered so a union takes
/// the wider scope.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default)]
pub enum CrossScope {
    /// Not scored; no pair classifier loads.
    #[default]
    Off,
    /// The manifest (or profile) pool and head.
    BudgetSlice,
    /// Every pool row up to the pool ceiling (developer log).
    WholePool,
}
