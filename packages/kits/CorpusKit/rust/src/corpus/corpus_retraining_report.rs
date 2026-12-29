// corpus_retraining_report.rs: `CorpusRetrainingReport`, the outcome of a budgeted retrain.

use super::*;

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct CorpusRetrainingReport {
    pub completed_model_ids: Vec<String>,
    pub skipped_model_ids: BTreeMap<String, RetrainingSkipReason>,
}
