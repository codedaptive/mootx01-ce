//! `IntentAtom`: one exact source span the selector treats as a unit.

/// An indivisible, exact source span used by intent-span selection.
///
/// Mirrors Python `IntentAtom` frozen dataclass from
/// `distill_plus_converter.py`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IntentAtom {
    /// Sequential index within the atom list.
    pub atom_id: usize,
    /// Code-point start (inclusive) within the full source string.
    pub start: usize,
    /// Code-point end (exclusive) within the full source string.
    pub end: usize,
    /// Verbatim text extracted from `source[start..end]`.
    pub text: String,
    /// Structural kind label (e.g. "sentence-or-entry", "heading").
    pub kind: String,
    /// Lowercased speaker tag if the atom is inside a dialogue turn.
    pub speaker: Option<String>,
    /// Atom IDs this atom depends on (must be selected together).
    pub dependencies: Vec<usize>,
    /// True when this atom must be included regardless of budget.
    pub hard_required: bool,
}
