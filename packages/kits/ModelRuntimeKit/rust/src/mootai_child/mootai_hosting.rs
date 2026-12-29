use std::ffi::OsString;
use std::path::PathBuf;

/// What a mootai child hosts beyond the packages loaded through it, which
/// `mootai serve` takes as start options: the span encoder's and pair scorer's
/// model directories, and the worker options it takes after `--` (the Tiny
/// worker's, which the caller supplies). Swift twin: `MootAIHosting`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MootAIHosting {
    /// The Arctic span encoder's model directory.
    pub span_encoder: Option<PathBuf>,
    /// The MiniLM pair scorer's model directory.
    pub pair_scorer: Option<PathBuf>,
    /// The options `mootai serve` takes after `--`.
    pub worker_arguments: Option<Vec<OsString>>,
}
