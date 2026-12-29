//! `impl Sessions`: the bounded table's construction and admission.

use std::collections::VecDeque;
use std::sync::{Arc, Mutex, PoisonError};

use uuid::Uuid;

use crate::surfaced_recall_ledger::SurfacedRecallLedger;
use crate::v2::memory_list::MemoryListCursorStore;

use super::super::session::Session;
use super::Sessions;

/// How many manager sessions keep state, so a host that mints a lane per
/// call cannot grow the table without bound. Past it the oldest session is
/// evicted: a cursor it issued is no longer known and its ledger is dropped.
const SESSION_CAPACITY: usize = 64;

impl Sessions {
    pub(crate) fn new() -> Self {
        Sessions { entries: Mutex::new(VecDeque::with_capacity(SESSION_CAPACITY)) }
    }

    /// The state of session `session_id` calling against `estate_id`,
    /// created on its first call. `None` when the session is known with a
    /// different estate: the caller context no longer matches the session.
    pub(crate) fn admit(&self, session_id: Uuid, estate_id: Uuid) -> Option<Arc<Session>> {
        let mut entries = self.entries.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some((_, session)) = entries.iter().find(|(id, _)| *id == session_id) {
            return (session.estate_id == estate_id).then(|| Arc::clone(session));
        }
        if entries.len() == SESSION_CAPACITY {
            entries.pop_front();
        }
        let session = Arc::new(Session {
            key: session_id.simple().to_string(),
            estate_id,
            recall_ledger: SurfacedRecallLedger::new(),
            cursors: Arc::new(MemoryListCursorStore::new()),
        });
        entries.push_back((session_id, Arc::clone(&session)));
        Some(session)
    }
}
