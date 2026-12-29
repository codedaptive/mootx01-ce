use std::fs;
use std::sync::{Arc, Mutex};

use genius_locus_kit::brain::duty_queue::DutyRetrainOutcome;
use mootx01_cli::commands::converge_debt_ledger::ConvergeDebtLedger;
use mootx01_cli::commands::keyword_reindex::KeywordReindex;
use mootx01_cli::commands::retrain_progress::RetrainProgress;
use mootx01_cli::commands::ssc_facts_convergence;
use mootx01_cli::commands::ssc_facts_outcome::SscFactsOutcome;
use mootx01_cli::commands::ssc_facts_payments::SscFactsPayments;

#[derive(Default)]
struct Payments {
    reindexes: usize,
    retrains: usize,
}

impl SscFactsPayments for Payments {
    fn pay_facts(&mut self, _: &mut dyn FnMut(usize)) -> Result<usize, String> { Ok(0) }
    fn reindex_keywords(&mut self) -> Result<Option<KeywordReindex>, String> {
        self.reindexes += 1;
        Ok(Some(KeywordReindex { reindexed: 0, missing: 0 }))
    }
    fn basis_retrain_owed(&mut self) -> Result<bool, String> { Ok(false) }
    fn pay_retrain(&mut self, _: Arc<dyn Fn(&RetrainProgress) + Send + Sync>) -> Result<DutyRetrainOutcome, String> {
        self.retrains += 1;
        Ok(DutyRetrainOutcome::Completed)
    }
}

#[test]
fn resumes_once_and_removes_debt_file() {
    let directory = tempfile::tempdir().unwrap();
    let ledger = ConvergeDebtLedger::new(directory.path());
    assert_eq!(ledger.file, directory.path().join("upgrade-owed.json"));
    fs::write(&ledger.file, br#"{"owed":{"ssc-facts-backfill":["keyword-reindex"]},"version":1}"#).unwrap();
    let lines = Arc::new(Mutex::new(Vec::<String>::new()));
    let sink = Arc::clone(&lines);
    let emit: Arc<dyn Fn(&str) + Send + Sync> = Arc::new(move |line| sink.lock().unwrap().push(line.to_owned()));
    let mut payments = Payments::default();

    let first = ssc_facts_convergence::run(&ledger, &mut payments, Arc::clone(&emit)).unwrap();
    assert_eq!(first, SscFactsOutcome { written: 0, keywords: Some(KeywordReindex { reindexed: 0, missing: 0 }), retrain_outcome: DutyRetrainOutcome::NoRetrainRan, documents: None });
    assert_eq!(payments.reindexes, 1);
    assert!(lines.lock().unwrap().iter().any(|line| line == "  ↻ ssc facts: an earlier upgrade stopped before this step finished; the work it owed runs now"));
    assert!(!ledger.file.exists());

    let second = ssc_facts_convergence::run(&ledger, &mut payments, emit).unwrap();
    assert_eq!(second, SscFactsOutcome { written: 0, keywords: None, retrain_outcome: DutyRetrainOutcome::NoRetrainRan, documents: None });
    assert_eq!(payments.reindexes, 1);
    assert_eq!(payments.retrains, 0);
    assert!(!ledger.file.exists());
}
