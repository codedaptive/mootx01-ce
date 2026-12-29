use super::CorpusAccountingVersionBinding;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct CorpusAccountingResourceToken {
    pub(crate) model_id: String,
    pub(crate) accounting_epoch: i64,
    pub(crate) revision: i64,
    pub(crate) model_versions: Vec<CorpusAccountingVersionBinding>,
}
