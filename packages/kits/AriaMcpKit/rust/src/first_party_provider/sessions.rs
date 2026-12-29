//! Per-session provider state: each manager session's `moot_memory_list`
//! cursors and surfaced-recall ledger, keyed by the lane's private session id.
//! Its impl is in `sessions/sessions_impl.rs`, a child module so the table
//! stays private.

mod sessions_impl;

use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

use uuid::Uuid;

use super::session::Session;

/// The bounded session table one dispatcher keeps.
pub(crate) struct Sessions {
    entries: Mutex<VecDeque<(Uuid, Arc<Session>)>>,
}
