// autonomic_governor/corpus_growth_probe_for_estate_corpus_growth_probe.rs
//
// `CorpusGrowthProbe` for `EstateCorpusGrowthProbe`.

use crate::dreaming_cycle::{CorpusGrowthProbe, DreamingError};

use super::estate_corpus_growth_probe::EstateCorpusGrowthProbe;

impl CorpusGrowthProbe for EstateCorpusGrowthProbe {
    fn maintain_scoped_basis(&mut self, now_epoch_secs: f64) -> Result<bool, DreamingError> {
        (self.maintain_scopes)(now_epoch_secs)
    }

    fn vocab_anchor(&self) -> Result<i64, DreamingError> {
        (self.vocab_anchor)()
    }

    fn reindex(&mut self, now_epoch_secs: f64) -> Result<bool, DreamingError> {
        (self.reindex)(now_epoch_secs)
    }
}
