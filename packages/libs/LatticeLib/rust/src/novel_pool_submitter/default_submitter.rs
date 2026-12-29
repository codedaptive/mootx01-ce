// novel_pool_submitter/default_submitter.rs — default_submitter, the Submitter for the default pool directory.

use super::{default_pool_dir, local_dir_submitter};
use crate::novel_token_cache::Submitter;
use std::time::SystemTime;

/// Returns a `Submitter` wired to the process-resolved default pool directory
/// (`default_pool_dir()`). Resolves the directory once and captures it, calling
/// the host-supplied `now` clock once per submission to an absolute directory.
///
/// If no trusted per-user location resolves, `default_pool_dir()` yields a
/// relative path (the `PathBuf::from(".")` sentinel). Submissions are plaintext
/// novel tokens, so writing them into whatever directory the process happens to
/// be running in is a disclosure, not a fallback. Return the no-op submitter
/// instead — the same shape `novel_token_cache` uses when pool submission is
/// not configured.
pub fn default_submitter<C>(now: C) -> Submitter
where
    C: Fn() -> SystemTime + Send + Sync + 'static,
{
    let dir = default_pool_dir();
    if !dir.is_absolute() {
        return Box::new(|_| {});
    }
    local_dir_submitter(dir, now)
}
