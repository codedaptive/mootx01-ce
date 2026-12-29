// dreaming_cycle/in_memory_corpus_growth_probe.rs
//
// The `InMemoryCorpusGrowthProbe` struct.

/// In-memory `CorpusGrowthProbe` for tests. Records reindex calls; does not
/// touch a live Corpus.
#[derive(Default)]
pub struct InMemoryCorpusGrowthProbe {
    /// The vocabulary anchor returned by `vocab_anchor()`. Tests set this to
    /// simulate vocabulary growth.
    pub vocab: i64,
    /// Timestamps (epoch-seconds) of `reindex()` calls, in call order.
    pub reindex_calls: Vec<f64>,
    /// Inject an error without recording a successful reindex.
    pub error_on_reindex: bool,
    /// Inject an incomplete, non-error reindex (`Ok(false)`).
    pub degraded_on_reindex: bool,
    /// Inject a vocabulary-anchor read error.
    pub error_on_vocab_anchor: bool,
    /// Inject a scoped-basis maintenance error.
    pub error_on_scoped_basis: bool,
    /// Inject an incomplete, non-error scoped-basis pass.
    pub degraded_on_scoped_basis: bool,
}
