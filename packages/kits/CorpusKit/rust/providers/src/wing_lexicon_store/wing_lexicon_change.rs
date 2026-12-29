//! `WingLexiconChange`.

use super::WingLexiconDocument;

/// One source change for `fold_mutations`: the source id the canonical
/// writer changed, the document it held before (if it was admitted to this
/// wing) and the document it holds now (if it is admitted to this wing).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WingLexiconChange {
    pub source_id: String,
    pub previous: Option<WingLexiconDocument>,
    pub current: Option<WingLexiconDocument>,
}
