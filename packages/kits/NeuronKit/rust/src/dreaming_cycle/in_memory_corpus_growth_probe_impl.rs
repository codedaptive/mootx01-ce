// dreaming_cycle/in_memory_corpus_growth_probe_impl.rs
//
// Inherent impl of `InMemoryCorpusGrowthProbe`.

use super::InMemoryCorpusGrowthProbe;

impl InMemoryCorpusGrowthProbe {
    /// Construct a probe with the given initial vocabulary anchor.
    pub fn new(vocab: i64) -> Self {
        Self { vocab, ..Default::default() }
    }
}
