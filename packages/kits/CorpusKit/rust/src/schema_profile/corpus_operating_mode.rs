// corpus_operating_mode.rs: `CorpusOperatingMode`, standalone or attached.

/// The operating mode a Corpus is constructed in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CorpusOperatingMode {
    Standalone,
    Attached,
}
