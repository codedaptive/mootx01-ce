//! `ReviewKind`: the three review session kinds.

/// The three review session kinds. Wire values match the Swift enum rawValue.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReviewKind {
    Morning,
    EndOfDay,
    Weekly,
}
