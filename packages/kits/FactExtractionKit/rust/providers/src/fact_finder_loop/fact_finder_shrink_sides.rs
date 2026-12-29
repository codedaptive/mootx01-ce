//! `FactFinderShrinkSides`: the sides a shrink trims.
/// The sides a shrink trims: left, right, or left then right.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FactFinderShrinkSides {
    Left,
    Right,
    Both,
}
