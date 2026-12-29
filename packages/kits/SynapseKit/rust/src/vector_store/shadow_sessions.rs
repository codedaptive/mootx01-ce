//! The process-wide registry of live shadow mutation sessions, which
//! `session_for_rows` searches.

use super::shadow_session::ShadowSession;
use std::sync::{Mutex, OnceLock, Weak};

pub(super) fn shadow_sessions() -> &'static Mutex<Vec<Weak<ShadowSession>>> {
    static SESSIONS: OnceLock<Mutex<Vec<Weak<ShadowSession>>>> = OnceLock::new();
    SESSIONS.get_or_init(|| Mutex::new(Vec::new()))
}
