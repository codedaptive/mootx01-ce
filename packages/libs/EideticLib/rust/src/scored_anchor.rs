//! Pure projection over a deterministic FDC anchor and caller-validated filing.
//! The anchor is carried through unchanged.
use crate::Anchor;
use lattice_lib::lattice_scoring::{LatticeScoreDisposition, LatticeScoreResult};

/// An anchor paired with the filing suggestion shown beside it.
#[derive(Debug, Clone, PartialEq)]
pub struct ScoredAnchor {
    pub anchor: Anchor,
    pub suggestion: Option<LatticeScoreResult>,
    /// Code of the first score, when the suggestion's disposition is `Scored`.
    pub suggested_code: Option<String>,
    /// Whether `suggested_code` equals `anchor.code`. `None` (not `false`) when there is no scored suggestion.
    pub agreement: Option<bool>,
    /// The suggestion's disposition. `None` when there is no suggestion.
    pub disposition: Option<LatticeScoreDisposition>,
}

/// Builds the scored view of `anchor` from an optional suggestion. The anchor is not altered.
pub fn scored_anchor(anchor: Anchor, suggestion: Option<LatticeScoreResult>) -> ScoredAnchor {
    let code = suggestion.as_ref().and_then(|result| {
        if result.disposition == LatticeScoreDisposition::Scored {
            result.scores.first().map(|score| score.code.clone())
        } else { None }
    });
    let agreement = code.as_ref().map(|code| code == &anchor.code);
    let disposition = suggestion.as_ref().map(|result| result.disposition);
    ScoredAnchor { anchor, suggestion, suggested_code: code, agreement, disposition }
}
