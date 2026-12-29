use super::{CorpusAccountingSnapshot, CorpusAccountingVersionBinding};

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct CorpusAccountingCheckpoint {
    pub(crate) scope_kind: String,
    pub(crate) resource_id: String,
    pub(crate) bootstrap_version: i64,
    pub(crate) accounting_epoch: i64,
    pub(crate) revision: i64,
    pub(crate) last_admission_sequence: i64,
    pub(crate) maintenance_state: String,
    pub(crate) model_versions: Vec<CorpusAccountingVersionBinding>,
    pub(crate) snapshot: Option<CorpusAccountingSnapshot>,
    pub(crate) updated_at_millis: i64,
}
