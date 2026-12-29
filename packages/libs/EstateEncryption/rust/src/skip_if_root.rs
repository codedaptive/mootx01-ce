//! Skips a test that would prove nothing as root.

use crate::{announce_skip, running_as_root};

/// Skip a test that would prove nothing as root. Returns `true` when the caller
/// should return at once; the skip is announced with `announce_skip`, so it is
/// visible in the run's output rather than silently passing.
#[cfg(all(test, unix))]
pub(crate) fn skip_if_root(test: &str, reason: &str) -> bool {
    if running_as_root() {
        announce_skip(test, reason);
        true
    } else {
        false
    }
}
