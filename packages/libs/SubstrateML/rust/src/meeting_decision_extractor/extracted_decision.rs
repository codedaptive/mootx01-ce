//! `ExtractedDecision`: One accepted decision line, fully normalized and ready to file.

use crate::conflict_projection::TypedConflictValue;

/// One accepted decision line, fully normalized and ready to file.
#[derive(Debug, Clone, PartialEq)]
pub struct ExtractedDecision {
    /// Entity exactly as written (canonicalization to a scoped conflict
    /// key happens at projection, not here — the extractor preserves
    /// the author's spelling for the KGFact subject).
    pub entity: String,
    /// Canonical dimension (the registered rule's spelling).
    pub dimension: String,
    /// The registered rule that accepted the value.
    pub rule_id: String,
    /// Value exactly as written (the KGFact object).
    pub raw_value: String,
    /// The rule-normalized typed value (proof-grade bytes).
    pub normalized_value: TypedConflictValue,
    /// For the `Replaces decision <id>:` form; None otherwise.
    pub replaces_id: Option<String>,
    /// 1-based line number in the transcript.
    pub line: usize,
}
