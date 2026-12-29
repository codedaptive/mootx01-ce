use std::collections::BTreeMap;

use fact_extraction_kit::*;

/// The answers a prefetch keeps, by each stage's exact inputs. Kept only while
/// `active`; outside a prefetch nothing is kept and every lookup misses.
/// Bounded by one batch's work. Swift twin: `SelectedStageMemo`.
#[derive(Default)]
pub(super) struct StageMemo(std::sync::Mutex<StageAnswers>);
#[derive(Default)]
struct StageAnswers {
    active: bool,
    // Each answer keeps the seconds its model call took, so the extraction
    // that reads it reports the call's time (`FactExtractionObservation`).
    /// By pass and the record's span texts.
    passes: BTreeMap<(usize, String), (FactSelectorPass, f64)>,
    generations: BTreeMap<String, (Option<String>, f64)>,
    scores: BTreeMap<String, (FactJudgment, f64)>,
}
impl StageMemo {
    fn with<T>(&self, f: impl FnOnce(&mut StageAnswers) -> T) -> T {
        f(&mut self.0.lock().unwrap_or_else(|poisoned| poisoned.into_inner()))
    }
    pub(super) fn reset(&self, active: bool) { self.with(|a| *a = StageAnswers { active, ..Default::default() }) }
    pub(super) fn pass(&self, pass: usize, record: &str) -> Option<(FactSelectorPass, f64)> {
        self.with(|a| a.passes.get(&(pass, record.to_string())).cloned())
    }
    pub(super) fn generation(&self, key: &str) -> Option<(Option<String>, f64)> { self.with(|a| a.generations.get(key).cloned()) }
    pub(super) fn score(&self, key: &str) -> Option<(FactJudgment, f64)> { self.with(|a| a.scores.get(key).copied()) }
    pub(super) fn keep_pass(&self, pass: usize, record: &str, value: &FactSelectorPass, seconds: f64) {
        self.with(|a| if a.active { a.passes.insert((pass, record.into()), (value.clone(), seconds)); })
    }
    pub(super) fn keep_generation(&self, key: &str, value: Option<String>, seconds: f64) {
        self.with(|a| if a.active { a.generations.insert(key.into(), (value, seconds)); })
    }
    pub(super) fn keep_score(&self, key: &str, value: FactJudgment, seconds: f64) {
        self.with(|a| if a.active { a.scores.insert(key.into(), (value, seconds)); })
    }
}
