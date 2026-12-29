use super::text_bytes::text_bytes;

/// One decoded KG `triples` row (named fields so the mapping call site
/// stays readable — the table has twelve columns).
pub(super) struct KgTripleRow {
    pub(super) id: String,
    pub(super) subject: String,
    pub(super) predicate: String,
    pub(super) object: String,
    pub(super) valid_from: Option<String>,
    pub(super) valid_to: Option<String>,
    /// SQLite's text rendering of the REAL `confidence` column (CAST in
    /// SQL, for deterministic float-to-text); parsed back to f64
    /// for `FactIR.confidence`, whose wire type is numeric.
    pub(super) confidence_text: Option<String>,
    pub(super) source_closet: Option<String>,
    pub(super) source_file: Option<String>,
    pub(super) source_drawer_id: Option<String>,
    pub(super) adapter_name: Option<String>,
    pub(super) extracted_at: Option<String>,
}

impl KgTripleRow {
    /// Total decoded text this row holds — its memory cost, charged to the
    /// import budget.
    pub(super) fn text_bytes(&self) -> usize {
        self.id.len()
            + self.subject.len()
            + self.predicate.len()
            + self.object.len()
            + text_bytes(self.valid_from.as_ref())
            + text_bytes(self.valid_to.as_ref())
            + text_bytes(self.confidence_text.as_ref())
            + text_bytes(self.source_closet.as_ref())
            + text_bytes(self.source_file.as_ref())
            + text_bytes(self.source_drawer_id.as_ref())
            + text_bytes(self.adapter_name.as_ref())
            + text_bytes(self.extracted_at.as_ref())
    }
}
