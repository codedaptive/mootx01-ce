use std::collections::BTreeSet;
use std::sync::{Arc, Mutex, PoisonError};

use genius_locus_kit::brain::duty_queue::DutyRetrainOutcome;

use super::basis_retrain_outcome::DEGRADED;
use super::converge_debt_recording::ConvergeDebtRecording;
use super::keyword_reindex::KeywordReindex;
use super::retrain_progress::RetrainProgress;
use super::ssc_facts_outcome::SscFactsOutcome;
use super::ssc_facts_payments::SscFactsPayments;

/// The step's name in the debt record.
pub const STEP: &str = "ssc-facts-backfill";
/// The debt item for the facts pass.
pub const FACTS_PASS: &str = "facts-pass";
/// The debt item for the keyword-only reindex.
pub const KEYWORD_REINDEX: &str = "keyword-reindex";
/// The debt item for the basis retrain.
pub const BASIS_RETRAIN: &str = "basis-retrain";

pub fn run(
    ledger: &dyn ConvergeDebtRecording,
    payments: &mut dyn SscFactsPayments,
    emit: Arc<dyn Fn(&str) + Send + Sync>,
) -> Result<SscFactsOutcome, String> {
    let owed = ledger.owed(STEP).unwrap_or_else(|error| {
        emit(&format!("  ⚠ ssc facts: the upgrade debt record could not be read ({error}); treating the keyword reindex as owed"));
        items(&[FACTS_PASS, KEYWORD_REINDEX])
    });
    if !owed.is_empty() {
        emit("  ↻ ssc facts: an earlier upgrade stopped before this step finished; the work it owed runs now");
    }
    ledger.record(STEP, &owed.union(&items(&[FACTS_PASS])).cloned().collect())?;
    let mut paid = 0;
    let written = payments.pay_facts(&mut |batch| {
        paid += batch;
        emit(&format!("  … ssc facts: {paid} drawer(s) written so far"));
    })?;
    if owed.is_empty() && written == 0 {
        ledger.clear(STEP)?;
        emit("  ✓ ssc facts: every drawer already carries its facts");
        return Ok(SscFactsOutcome { written: 0, keywords: None, retrain_outcome: DutyRetrainOutcome::NoRetrainRan, documents: None });
    }
    let keywords = if owed.contains(KEYWORD_REINDEX) || owed.contains(FACTS_PASS) || written > 0 {
        let mut next = owed.clone();
        next.remove(FACTS_PASS);
        next.insert(KEYWORD_REINDEX.to_owned());
        ledger.record(STEP, &next)?;
        rebuild_keywords(written, payments, &*emit)?
    } else {
        None
    };
    let resuming_retrain = owed.contains(BASIS_RETRAIN);
    if !(resuming_retrain || payments.basis_retrain_owed()?) {
        ledger.clear(STEP)?;
        return Ok(SscFactsOutcome { written, keywords, retrain_outcome: DutyRetrainOutcome::NoRetrainRan, documents: None });
    }
    let (retrain_outcome, documents) = retrain_basis(ledger, resuming_retrain, payments, emit)?;
    Ok(SscFactsOutcome { written, keywords, retrain_outcome, documents })
}

fn items(names: &[&str]) -> BTreeSet<String> {
    names.iter().map(|name| (*name).to_owned()).collect()
}

/// The keyword-only reindex and its two lines.
fn rebuild_keywords(
    written: usize,
    payments: &mut dyn SscFactsPayments,
    emit: &dyn Fn(&str),
) -> Result<Option<KeywordReindex>, String> {
    emit(&if written > 0 {
        format!("  … ssc facts: {written} drawer(s) gained facts; rebuilding the keyword (BM25) documents of every indexed drawer; no vector is re-embedded")
    } else {
        "  … ssc facts: no drawer gained facts this run; rebuilding the keyword (BM25) documents of every indexed drawer, as the earlier upgrade owed; no vector is re-embedded".to_owned()
    });
    let Some(report) = payments.reindex_keywords()? else {
        emit(&format!("  ✓ ssc facts: {written} drawer(s) written; this estate has no keyword index"));
        return Ok(None);
    };
    let missing = if report.missing > 0 { format!(", {} indexed id(s) had no source", report.missing) } else { String::new() };
    emit(&format!("  ✓ ssc facts: {written} drawer(s) written; keyword documents rebuilt for {} drawer(s){missing}", report.reindexed));
    Ok(Some(report))
}

fn retrain_basis(
    ledger: &dyn ConvergeDebtRecording,
    resuming: bool,
    payments: &mut dyn SscFactsPayments,
    emit: Arc<dyn Fn(&str) + Send + Sync>,
) -> Result<(DutyRetrainOutcome, Option<usize>), String> {
    ledger.record(STEP, &items(&[BASIS_RETRAIN]))?;
    emit(if resuming {
        "  … ssc facts: resuming the basis retrain an earlier upgrade started"
    } else {
        "  … ssc facts: the corpus basis is owed a retrain (CorpusKit B-25); retraining it"
    });
    let documents = Arc::new(Mutex::new(None));
    let last = Arc::clone(&documents);
    let progress = Arc::clone(&emit);
    let outcome = payments.pay_retrain(Arc::new(move |report: &RetrainProgress| {
        *last.lock().unwrap_or_else(PoisonError::into_inner) = Some(report.total);
        progress(&format!("  … ssc facts retrain: {} {} — {}/{}", report.phase, report.model_id, report.done, report.total));
    }))?;
    let total = *documents.lock().unwrap_or_else(PoisonError::into_inner);
    match outcome {
        DutyRetrainOutcome::Completed => {
            ledger.clear(STEP)?;
            let over = total.map(|count| format!(" over {count} document(s)")).unwrap_or_default();
            emit(&format!("  ✓ ssc facts: basis retrained{over}"));
        }
        DutyRetrainOutcome::Degraded => emit(&format!("  ⚠ ssc facts: {DEGRADED}")),
        DutyRetrainOutcome::NoRetrainRan => {}
    }
    Ok((outcome, total))
}
