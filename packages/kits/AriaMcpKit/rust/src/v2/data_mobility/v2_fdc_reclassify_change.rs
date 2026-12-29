//! `V2FdcReclassifyChange`: one anchor change of a reclassify run.

/// One anchor change recorded in `V2ReclassifyFdcReport.changes`. Capped at 25
/// entries per scan per the data contract §3 (changes_omitted carries the rest).
#[derive(Debug, Clone, PartialEq)]
pub struct V2FdcReclassifyChange {
    /// Drawer id.
    pub id: String,
    /// UDC code before reclassify.
    pub old_code: String,
    /// UDC code after reclassify.
    pub new_code: String,
    /// Wikidata QID before reclassify; omitted when the drawer had no QID.
    pub old_qid: Option<String>,
    /// Wikidata QID after re-lookup; omitted when the re-lookup produced no QID.
    pub new_qid: Option<String>,
    pub result_id: Option<String>,
    pub source_revision_digest: Option<String>,
    pub raw_score: Option<f64>,
    pub package_id: Option<String>,
    pub policy_profile_id: Option<String>,
}
