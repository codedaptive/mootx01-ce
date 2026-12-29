//! `V2FdcScorerSelection`: one learned-scorer result a caller selects.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct V2FdcScorerSelection {
    pub source_id: String, pub result_id: String, pub source_revision_digest: String,
}
