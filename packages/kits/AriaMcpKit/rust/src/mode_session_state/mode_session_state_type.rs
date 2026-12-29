//! `ModeSessionState`: the session-scoped sticky mode state and call counters.

use std::sync::Mutex;

use super::ModeSessionStateInner;

/// Session-scoped mode sticky state and call counters.
///
/// Thread-safe via `Mutex`. Create one instance per `Dispatcher`; for HTTP
/// where per-client isolation is required, inject a fresh instance per request.
pub struct ModeSessionState {
    pub(super) inner: Mutex<ModeSessionStateInner>,
}
