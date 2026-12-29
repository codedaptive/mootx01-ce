//! The Jev transport's per-step timeout.
use std::time::Duration;

/// The read and write timeout (the TypeSafe SDK's default), also the connect
/// timeout.
pub const JEV_TIMEOUT: Duration = Duration::from_secs(10);
