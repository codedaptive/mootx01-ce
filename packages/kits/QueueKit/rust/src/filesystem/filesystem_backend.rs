// FilesystemBackend: the maildir queue backend (QUEUEKIT_SPEC I-2, I-3, B-1 to B-7, C-7).

use std::path::PathBuf;
use std::sync::Arc;

use crate::backend::QueueClaimGate;
use crate::completion_clock::CompletionClock;

pub struct FilesystemBackend {
    pub(super) root: PathBuf,
    pub(super) hlc: CompletionClock,
    pub(super) claim_gate: Option<Arc<dyn QueueClaimGate>>,
}
