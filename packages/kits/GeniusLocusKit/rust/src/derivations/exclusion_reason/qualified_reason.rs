// qualified_reason.rs: a parsed qualified-exclusion reason.

use std::collections::BTreeMap;

use crate::derivations::DerivationCoverage;

use super::ExclusionClause;

/// A parsed reason.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum QualifiedReason {
    Exclusions(Vec<ExclusionClause>),
    /// The routing body: the exclusions (None when the writer had none) and the
    /// template-selection receipts by work-key digest, never empty.
    Routing { exclusions: Option<Vec<ExclusionClause>>, selections: BTreeMap<String, DerivationCoverage> },
}

impl QualifiedReason {
    /// The exclusion clauses and the selections, whichever form was written.
    pub(crate) fn parts(self) -> (Vec<ExclusionClause>, BTreeMap<String, DerivationCoverage>) {
        match self {
            Self::Exclusions(clauses) => (clauses, BTreeMap::new()),
            Self::Routing { exclusions, selections } => (exclusions.unwrap_or_default(), selections),
        }
    }
}
