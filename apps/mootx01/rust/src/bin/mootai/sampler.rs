//! `Sampler`: a `sample` of this process while the items run.

use std::path::PathBuf;

/// `sample <this process> 2` while the items run; the marks it caught.
pub(super) struct Sampler { pub(super) child: Option<std::process::Child>, pub(super) file: PathBuf }
