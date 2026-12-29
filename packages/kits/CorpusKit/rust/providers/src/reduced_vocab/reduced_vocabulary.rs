use std::collections::HashMap;

/// A frozen reduced vocabulary: the ordered kept terms plus the maps to remap
/// full-vocab TF rows to reduced columns at train time and query terms to
/// reduced columns at projection time.
pub struct ReducedVocabulary {
    /// Kept terms in reduced-column order (column i == `kept_terms[i]`).
    pub kept_terms: Vec<String>,
    /// term → reduced column — the projection / serialization map.
    pub term_to_column: HashMap<String, usize>,
    /// full-vocab index → reduced column — remaps TF rows at train time.
    pub full_index_to_column: HashMap<usize, usize>,
}

impl ReducedVocabulary {
    /// Number of reduced columns.
    pub fn size(&self) -> usize {
        self.kept_terms.len()
    }
}
