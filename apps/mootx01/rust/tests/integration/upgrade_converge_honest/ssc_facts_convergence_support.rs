use genius_locus_kit::brain::duty_queue::DutyRetrainOutcome;

use std::collections::BTreeSet;
use std::sync::{Arc, Mutex};

use mootx01_cli::commands::converge_debt_recording::ConvergeDebtRecording;
use mootx01_cli::commands::keyword_reindex::KeywordReindex;
use mootx01_cli::commands::retrain_progress::RetrainProgress;
use mootx01_cli::commands::ssc_facts_convergence::run;
use mootx01_cli::commands::ssc_facts_outcome::SscFactsOutcome;
use mootx01_cli::commands::ssc_facts_payments::SscFactsPayments;

/// What the fake's payments log (`None` logs nothing) and return.
#[derive(Clone)]
pub(crate) struct Script {
    pub(crate) facts: Option<&'static str>,
    pub(crate) batches: Vec<usize>,
    pub(crate) written: Result<usize, String>,
    pub(crate) reindex: Option<&'static str>,
    pub(crate) keywords: Result<Option<KeywordReindex>, String>,
    pub(crate) gate: Option<&'static str>,
    pub(crate) owed: Result<bool, String>,
    pub(crate) retrain: Option<&'static str>,
    pub(crate) reports: Vec<RetrainProgress>,
    pub(crate) retrain_outcome: Result<DutyRetrainOutcome, String>,
}

pub(crate) fn script() -> Script {
    Script { facts: None, batches: vec![], written: Ok(0), reindex: None, keywords: Ok(None), gate: None,
        owed: Ok(false), retrain: None, reports: vec![], retrain_outcome: Ok(DutyRetrainOutcome::Completed) }
}

#[derive(Default)]
pub(crate) struct State { debt: BTreeSet<String>, entries: Vec<String>, pub(crate) fail_read: bool, pub(crate) fail_record: bool }

/// The debt record and the payments in one: every call, payment and emitted line lands in one log.
#[derive(Clone)]
pub(crate) struct FactsRecorder { pub(crate) state: Arc<Mutex<State>>, script: Script }

impl FactsRecorder {
    pub(crate) fn new(initial: &[&str], script: Script) -> Self {
        let debt = initial.iter().map(|item| (*item).to_owned()).collect();
        Self { state: Arc::new(Mutex::new(State { debt, ..State::default() })), script }
    }
    pub(crate) fn with(&self, script: Script) -> Self { Self { state: Arc::clone(&self.state), script } }
    fn add(&self, line: &str) { self.state.lock().unwrap().entries.push(line.to_owned()); }
    fn note(&self, label: Option<&str>) { if let Some(label) = label { self.add(label); } }
    fn emitter(&self) -> Arc<dyn Fn(&str) + Send + Sync> { let me = self.clone(); Arc::new(move |line| me.add(line)) }
    pub(crate) fn log(&self) -> Vec<String> { self.state.lock().unwrap().entries.clone() }
    pub(crate) fn remaining(&self) -> BTreeSet<String> { self.state.lock().unwrap().debt.clone() }
    pub(crate) fn run(&self) -> Result<SscFactsOutcome, String> { run(self, &mut self.clone(), self.emitter()) }
}

impl ConvergeDebtRecording for FactsRecorder {
    fn owed(&self, step: &str) -> Result<BTreeSet<String>, String> {
        let mut state = self.state.lock().unwrap();
        state.entries.push(format!("owed {step}"));
        if state.fail_read { Err("read failure".into()) } else { Ok(state.debt.clone()) }
    }
    fn record(&self, step: &str, owes: &BTreeSet<String>) -> Result<(), String> {
        let mut state = self.state.lock().unwrap();
        state.entries.push(format!("record {step} {}", owes.iter().cloned().collect::<Vec<_>>().join(",")));
        if state.fail_record { return Err("record failure".into()); }
        state.debt = owes.clone();
        Ok(())
    }
    fn clear(&self, step: &str) -> Result<(), String> {
        let mut state = self.state.lock().unwrap();
        state.entries.push(format!("clear {step}"));
        state.debt.clear();
        Ok(())
    }
}

impl SscFactsPayments for FactsRecorder {
    fn pay_facts(&mut self, batch: &mut dyn FnMut(usize)) -> Result<usize, String> {
        self.note(self.script.facts);
        self.script.batches.iter().for_each(|paid| batch(*paid));
        self.script.written.clone()
    }
    fn reindex_keywords(&mut self) -> Result<Option<KeywordReindex>, String> {
        self.note(self.script.reindex);
        self.script.keywords.clone()
    }
    fn basis_retrain_owed(&mut self) -> Result<bool, String> {
        self.note(self.script.gate);
        self.script.owed.clone()
    }
    fn pay_retrain(&mut self, progress: Arc<dyn Fn(&RetrainProgress) + Send + Sync>) -> Result<DutyRetrainOutcome, String> {
        self.note(self.script.retrain);
        self.script.reports.iter().for_each(|report| progress(report));
        self.script.retrain_outcome.clone()
    }
}

pub(crate) fn set(items: &[&str]) -> BTreeSet<String> { items.iter().map(|item| (*item).to_owned()).collect() }
pub(crate) fn kw(reindexed: usize, missing: usize) -> Option<KeywordReindex> { Some(KeywordReindex { reindexed, missing }) }
pub(crate) fn report(phase: &str, done: usize, total: usize) -> RetrainProgress {
    RetrainProgress { phase: phase.into(), model_id: "lsa-v1".into(), done, total }
}
pub(crate) const RESUME: &str = "  ↻ ssc facts: an earlier upgrade stopped before this step finished; the work it owed runs now";
pub(crate) const GAINED_3: &str = "  … ssc facts: 3 drawer(s) gained facts; rebuilding the keyword (BM25) documents of every indexed drawer; no vector is re-embedded";
pub(crate) const NONE_GAINED: &str = "  … ssc facts: no drawer gained facts this run; rebuilding the keyword (BM25) documents of every indexed drawer, as the earlier upgrade owed; no vector is re-embedded";
