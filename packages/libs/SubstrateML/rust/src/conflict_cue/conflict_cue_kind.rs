//! `ConflictCueKind`: the kind of lexical conflict evidence found.


/// The kind of lexical conflict evidence found between two strings.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConflictCueKind {
    /// Same token template, differing only in digit-bearing positions.
    ValueDivergence,
    /// Same content with a negation cue on exactly one side.
    NegationAsymmetry,
    /// Revision/supersession marker over substantially similar content.
    MarkerRevision,
    /// Shared leading anchor with word-valued (digit-free) divergent
    /// tails on both sides — mutually exclusive word values over the
    /// same subject ("works at Acme Robotics" vs "works at Northwind
    /// Analytics"). Score is structurally clamped below
    /// `STRONG_THRESHOLD`; see `evaluate`.
    WordExclusion,
    /// No conflict evidence.
    None,
}
