// dreaming_cycle/corpus_growth_probe_for_in_memory_corpus_growth_probe.rs
//
// `CorpusGrowthProbe` for `InMemoryCorpusGrowthProbe`.

use super::{CorpusGrowthProbe, DreamingError, InMemoryCorpusGrowthProbe};

impl CorpusGrowthProbe for InMemoryCorpusGrowthProbe {
    fn maintain_scoped_basis(&mut self, _now_epoch_secs: f64) -> Result<bool, DreamingError> {
        if self.error_on_scoped_basis {
            return Err(DreamingError::OperationFailed("injected scoped-basis failure".into()));
        }
        Ok(!self.degraded_on_scoped_basis)
    }

    fn vocab_anchor(&self) -> Result<i64, DreamingError> {
        if self.error_on_vocab_anchor {
            return Err(DreamingError::OperationFailed("injected vocabulary read failure".into()));
        }
        Ok(self.vocab)
    }

    fn reindex(&mut self, now_epoch_secs: f64) -> Result<bool, DreamingError> {
        if self.error_on_reindex {
            return Err(DreamingError::OperationFailed("injected reindex failure".into()));
        }
        if self.degraded_on_reindex { return Ok(false); }
        self.reindex_calls.push(now_epoch_secs);
        Ok(true)
    }
}
