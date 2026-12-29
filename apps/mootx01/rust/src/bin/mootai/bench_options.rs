//! `BenchOptions`: the options `mootai bench` takes.

use std::path::PathBuf;

/// The options `mootai bench` takes.
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct BenchOptions {
    /// encoder / pair: the model directory; classifier: a package descriptor JSON file.
    pub(super) model: PathBuf,
    pub(super) kind: String,
    pub(super) inputs: PathBuf,
    pub(super) repeats: usize,
    /// Hold the Neural Engine from a second process while the bench runs.
    pub(super) stress: bool,
    /// The stress process: the same workload without output, pass after pass,
    /// until killed or until its parent has gone (a pass in flight finishes first).
    pub(super) hold: bool,
    /// The Windows holder's parent; Unix detects its parent pid changing.
    pub(super) parent: Option<u32>,
    pub(super) gpu_first: Vec<String>,
    pub(super) threads: Option<usize>,
    pub(super) nuextract: Vec<String>,
}
