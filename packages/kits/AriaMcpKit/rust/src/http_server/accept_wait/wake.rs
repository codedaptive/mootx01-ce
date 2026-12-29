//! [`Wake`]: the stopping side of the accept wait.

#[cfg(unix)]
use std::os::unix::net::UnixStream;

/// The stopping side: the wake pair's write end, `None` when the pair
/// could not be made.
#[cfg(unix)]
pub(in crate::http_server) struct Wake(
    // Read only by `wake()`, called only from `HttpServerHandle::stop`, which has no product caller.
    #[cfg_attr(not(any(test, feature = "test-seams")), allow(dead_code))] pub(super) Option<UnixStream>,
);

/// The stopping side: nothing to wake, the retry interval bounds the stop.
#[cfg(not(unix))]
pub(in crate::http_server) struct Wake;
