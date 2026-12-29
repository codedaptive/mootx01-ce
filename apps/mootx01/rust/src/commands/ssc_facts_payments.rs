use std::sync::Arc;

use genius_locus_kit::brain::duty_queue::DutyRetrainOutcome;

use super::keyword_reindex::KeywordReindex;
use super::retrain_progress::RetrainProgress;

pub trait SscFactsPayments {
    fn pay_facts(&mut self, batch: &mut dyn FnMut(usize)) -> Result<usize, String>;
    fn reindex_keywords(&mut self) -> Result<Option<KeywordReindex>, String>;
    fn basis_retrain_owed(&mut self) -> Result<bool, String>;
    fn pay_retrain(&mut self, progress: Arc<dyn Fn(&RetrainProgress) + Send + Sync>) -> Result<DutyRetrainOutcome, String>;
}
