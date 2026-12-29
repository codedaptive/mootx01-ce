//! What the reporting swap did to the original and each sidelined sibling.

use crate::SiblingOutcome;
use std::path::PathBuf;

/// What the reporting swap did to the original and to each sidelined sibling.
/// The original's fields carry the same meaning as in `SwapOutcome`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SwapFiles {
    /// Where the trash seam put the aside original, when it trashed the original.
    pub trashed_original_url: Option<PathBuf>,
    /// The aside path the original still sits at, when the seam returned that
    /// path unchanged or failed.
    pub untrashed_original_path: Option<String>,
    /// One entry per sibling the swap moved aside, `-wal` before `-shm`.
    pub siblings: Vec<SiblingOutcome>,
}
