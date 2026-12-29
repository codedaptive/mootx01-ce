// codechi:test zit
//! Scoped LSA maintenance must not inherit the estate RI vocabulary gate.
use neuron_kit::dreaming_cycle::{CorpusGrowthProbe, DreamingError, DreamingDaemon, DreamingPolicy};

#[derive(Default)]
struct ScopedProbe {
    scoped_calls: Vec<f64>,
    legacy_calls: usize,
    completed: bool,
    vocab: i64,
}
impl CorpusGrowthProbe for ScopedProbe {
    fn maintain_scoped_basis(&mut self, now: f64) -> Result<bool, DreamingError> {
        self.scoped_calls.push(now);
        Ok(self.completed)
    }
    fn vocab_anchor(&self) -> Result<i64, DreamingError> { Ok(self.vocab) }
    fn reindex(&mut self, _now: f64) -> Result<bool, DreamingError> {
        self.legacy_calls += 1;
        Ok(true)
    }
}

#[test]
fn missing_or_failed_wing_retries_without_estate_vocabulary_growth() {
    let _guard = crate::serial::shared();
    let mut daemon = DreamingDaemon::new(DreamingPolicy::default());
    let mut probe = ScopedProbe { vocab: 10, ..Default::default() };
    daemon.check_corpus_growth(1_800_000_000.0, &mut probe);
    probe.completed = true;
    daemon.check_corpus_growth(1_800_000_060.0, &mut probe);
    assert_eq!(probe.scoped_calls, [1_800_000_000.0, 1_800_000_060.0]);
    assert_eq!(probe.legacy_calls, 0);
}

#[test]
fn independent_ri_drift_still_retrains_after_scoped_maintenance() {
    let _guard = crate::serial::shared();
    let mut daemon = DreamingDaemon::new(DreamingPolicy::default());
    let mut probe = ScopedProbe { vocab: 10, ..Default::default() };
    daemon.check_corpus_growth(1_800_000_000.0, &mut probe);
    probe.vocab = 100;
    daemon.check_corpus_growth(1_800_000_060.0, &mut probe);
    assert_eq!(probe.scoped_calls.len(), 2);
    assert_eq!(probe.legacy_calls, 1);
}
