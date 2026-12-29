use genius_locus_kit::brain::duty_queue::DutyRetrainOutcome;

use super::keyword_reindex::KeywordReindex;

#[derive(Debug, PartialEq, Eq)]
pub struct SscFactsOutcome {
    pub written: usize,
    pub keywords: Option<KeywordReindex>,
    pub retrain_outcome: DutyRetrainOutcome,
    pub documents: Option<usize>,
}
