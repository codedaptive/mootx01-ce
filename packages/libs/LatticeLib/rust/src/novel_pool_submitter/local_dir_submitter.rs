// novel_pool_submitter/local_dir_submitter.rs — local_dir_submitter, a Submitter that writes into one directory.

use super::write_submission::write_submission;
use crate::novel_token_cache::{PoolSubmission, Submitter};
use std::path::PathBuf;
use std::time::SystemTime;

// ─── Submitter factory ────────────────────────────────────────────────────────

/// Returns a `Submitter` that writes each `PoolSubmission` as a JSON file
/// into `dir`. The directory is created lazily on first submission. The
/// host-supplied `now` clock is called once per submission.
///
/// File name: `pool_<13-digit epoch-ms>_<8 hex>.json`. Milliseconds are floored,
/// clamped to 0 before the epoch and to 9_999_999_999_999 at the upper end, then
/// zero-padded to 13 digits. The 8 lowercase hex digits are random per call.
/// Names sort by clamped millisecond time; equal times use random lexical order.
///
/// Submission is fire-and-forget: if directory creation or the file write
/// fails, the failure is printed to stderr and the batch is discarded for
/// this drain cycle. No retry. No panic.
pub fn local_dir_submitter<C>(dir: PathBuf, now: C) -> Submitter
where
    C: Fn() -> SystemTime + Send + Sync + 'static,
{
    Box::new(move |submission: PoolSubmission| {
        write_submission(&submission, &dir, now());
    })
}
