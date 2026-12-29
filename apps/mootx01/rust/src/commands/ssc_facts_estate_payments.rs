//! commands/ssc_facts_estate_payments.rs — the `ssc-facts-backfill` step's
//! payments on an open estate, through its coordinator: the facts-backfill
//! duty, the keyword-only reindex, CorpusKit's B-25 retrain gate and the
//! retrain-basis duty. All four payments' errors print as their Display text:
//! the two duty payments' GeniusLocusKitError, and the keyword reindex's and
//! the retrain gate's VerbDispatchError. A closed estate prints GLK's
//! `EstateNotOpen` text, as Swift does for the same failure.

use std::sync::Arc;

use genius_locus_kit::brain::duty_queue::{DutyKind, DutyRetrainOutcome};
use genius_locus_kit::coordinator::RebuildProgress;
use genius_locus_kit::{EstateCoordinator, EstateHandle};

use super::keyword_reindex::KeywordReindex;
use super::retrain_progress::RetrainProgress;
use super::ssc_facts_payments::SscFactsPayments;

/// The payments on the estate `handle` names, at the command's epoch-millisecond `now_ms`.
pub(crate) struct EstatePayments<'a> {
    /// The estate's coordinator, held locked by the caller.
    pub(crate) coord: &'a mut EstateCoordinator,
    /// The open estate.
    pub(crate) handle: EstateHandle,
    /// The clock the duty settle loops start from.
    pub(crate) now_ms: i64,
}

impl SscFactsPayments for EstatePayments<'_> {
    fn pay_facts(&mut self, batch: &mut dyn FnMut(usize)) -> Result<usize, String> {
        self.coord
            .pay_duty_until_settled_with(&self.handle, DutyKind::FactsBackfill, self.now_ms, |report| batch(report.units_paid))
            .map(|report| report.units_paid)
            .map_err(|e| e.to_string())
    }

    fn reindex_keywords(&mut self) -> Result<Option<KeywordReindex>, String> {
        self.coord
            .reindex_keywords(&self.handle)
            .map(|report| report.map(|r| KeywordReindex { reindexed: r.reindexed, missing: r.missing }))
            .map_err(|e| e.to_string())
    }

    fn basis_retrain_owed(&mut self) -> Result<bool, String> {
        self.coord.basis_retrain_owed(&self.handle).map_err(|e| e.to_string())
    }

    fn pay_retrain(&mut self, progress: Arc<dyn Fn(&RetrainProgress) + Send + Sync>) -> Result<DutyRetrainOutcome, String> {
        self.coord.set_rebuild_progress_observer(&self.handle, Some(Arc::new(move |p: &RebuildProgress| {
            progress(&RetrainProgress { phase: p.phase.as_str().to_string(), model_id: p.model_id.clone(), done: p.done, total: p.total });
        })));
        let paid = self.coord.pay_duty_until_settled(&self.handle, DutyKind::RetrainBasis, self.now_ms);
        self.coord.set_rebuild_progress_observer(&self.handle, None);
        paid.map(|report| report.retrain_outcome).map_err(|e| e.to_string())
    }
}

