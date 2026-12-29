//! `StoredReference`: a reference row's comparison fields in `fold_mutations`.

use super::WingLexiconDocument;

/// A reference row's comparison fields as `fold_mutations` holds them in
/// memory; a field that did not decode never matches a document.
#[derive(Clone, Debug)]
pub(super) struct StoredReference { pub(super) revision: Option<i64>, pub(super) digest: Option<String> }
impl StoredReference {
    pub(super) fn matches(&self, doc: &WingLexiconDocument) -> bool {
        self.revision == Some(doc.revision) && self.digest.as_deref() == Some(doc.digest.as_str())
    }
}
