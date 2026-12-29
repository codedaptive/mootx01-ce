// derivation_source_snapshot.rs: a source revision's text and its eligibility.

use crate::derivations::SourceRevision;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DerivationSourceSnapshot {
    pub revision: SourceRevision,
    pub text: String,
    pub eligible: bool,
    pub authorized: bool,
}

impl DerivationSourceSnapshot {
    pub fn new(revision: SourceRevision, text: impl Into<String>, eligible: bool, authorized: bool) -> Self {
        Self { revision, text: text.into(), eligible, authorized }
    }
}
