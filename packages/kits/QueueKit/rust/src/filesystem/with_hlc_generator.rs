// FilesystemBackend::with_hlc_generator: open a maildir with a given completion generator; a second inherent impl block of FilesystemBackend, beside filesystem_backend_impl.rs.

use std::path::PathBuf;

use substrate_types::hlc::HLCGenerator;

use super::FilesystemBackend;
use crate::completion_clock::CompletionClock;
use crate::error::QueueError;

impl FilesystemBackend {
    /// Opens the maildir at `root`, stamping completions with `generator`.
    /// The twin of Swift's `init(root:hlcGenerator:)`.
    pub fn with_hlc_generator(
        root: impl Into<PathBuf>,
        generator: HLCGenerator,
    ) -> Result<Self, QueueError> {
        let me = FilesystemBackend {
            root: root.into(),
            hlc: CompletionClock::new(generator),
            claim_gate: None,
        };
        me.ensure_maildir()?;
        me.clean_stale_tmp()?;
        Ok(me)
    }
}
