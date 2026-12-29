//! `HANG_BACKSTOP`: the shared bound on test child, stub and fixture waits.

use std::time::Duration;

/// Shared hang backstop for test child, stub and fixture waits. The
/// allowance gives those waits headroom under host load; a sufficiently
/// delayed event can still exceed it.
pub const HANG_BACKSTOP: Duration = Duration::from_secs(600);
