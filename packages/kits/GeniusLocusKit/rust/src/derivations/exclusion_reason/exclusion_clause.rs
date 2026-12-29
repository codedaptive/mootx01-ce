// exclusion_clause.rs: one clause of a qualified-exclusion reason.

use crate::derivations::SourceByteRange;

/// One clause: the cited qualification's work-key digest, its scope (None for
/// a whole-source qualification) and the shapes it excludes, in written order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ExclusionClause {
    pub digest: String,
    pub scope: Option<Vec<SourceByteRange>>,
    pub shapes: Vec<String>,
}
