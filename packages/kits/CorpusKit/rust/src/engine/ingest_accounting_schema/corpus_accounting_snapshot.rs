use super::CorpusAccountingResourceToken;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct CorpusAccountingSnapshot {
    pub(crate) estate_epoch: i64,
    pub(crate) estate_revision: i64,
    pub(crate) resources: Vec<CorpusAccountingResourceToken>,
}
