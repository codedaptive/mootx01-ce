//! What became of one sidelined sibling of the original.

use std::path::PathBuf;

/// What became of one sidelined sibling (`-wal` or `-shm`) of the original. The
/// same rules that classify the original apply to it (see
/// `swap_in_encrypted_copy_reporting`), so exactly one of `trashed_url` and
/// `untrashed_path` is set.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SiblingOutcome {
    /// The suffix the sibling carried beside the original: `"-wal"` or `"-shm"`.
    pub suffix: String,
    /// Where the trash seam put the sibling, when it trashed the sibling.
    pub trashed_url: Option<PathBuf>,
    /// The sidelined path the sibling still sits at, when the seam returned that
    /// path unchanged or failed.
    pub untrashed_path: Option<String>,
}
