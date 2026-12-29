//! A shadow mutation session: the transaction rows one boundary exposes and
//! the guards on entering, writing and closing it, with the list of live
//! sessions. Its state, effect log entry, operation guard and the registry
//! search `session_for_rows` (`session_for_rows.rs`) are re-exported here so
//! the session's callers name them through this module. The registry of live
//! sessions is `shadow_sessions` (`shadow_sessions.rs`).

use super::{HotState, ShadowAdmission};
use crate::error::SynapseKitError;
use persistence_kit::{RowStore, StorageError, StorageResult};
use std::sync::{Arc, Condvar, Mutex, OnceLock, Weak};

pub(super) use super::session_for_rows::session_for_rows;
pub(super) use super::shadow_effect::ShadowEffect;
pub(super) use super::shadow_operation::ShadowOperation;
pub(super) use super::shadow_session_state::ShadowSessionState;

/// Only transaction rows carry a session; an escaped wrapper retains its closed gate.
pub(crate) struct ShadowSession {
    pub(super) admission: Arc<ShadowAdmission>,
    pub(super) owner: Weak<Mutex<HotState>>,
    pub(super) rows: Arc<dyn RowStore>,
    pub(super) wrapper: OnceLock<Weak<dyn RowStore>>,
    pub(super) thread: std::thread::ThreadId,
    pub(super) state: Mutex<ShadowSessionState>,
    pub(super) finished: Condvar,
}

impl ShadowSession {
    pub(super) fn enter(self: &Arc<Self>) -> StorageResult<ShadowOperation> {
        let mut state = self.state.lock().unwrap_or_else(|p| p.into_inner());
        let refusal = if state.closed {
            Some(StorageError::TransactionEnded { detail: "shadow mutation session is closed".into() })
        } else if self.thread != std::thread::current().id() {
            Some(StorageError::TransactionConflict { detail: "shadow mutation session belongs to another thread".into() })
        } else if state.in_flight {
            Some(StorageError::TransactionConflict { detail: "a shadow mutation session operation is already running".into() })
        } else { None };
        if let Some(error) = refusal {
            state.poisoned = true;
            return Err(error);
        }
        state.in_flight = true;
        Ok(ShadowOperation { session: Arc::clone(self) })
    }

    pub(super) fn invalid(&self, detail: &str) -> SynapseKitError {
        self.state.lock().unwrap_or_else(|p| p.into_inner()).poisoned = true;
        SynapseKitError::InvalidPayload(detail.into())
    }

    pub(super) fn participant(self: &Arc<Self>) -> Result<ShadowOperation, SynapseKitError> {
        self.enter().map_err(|error| match error {
            StorageError::TransactionEnded { detail } | StorageError::TransactionConflict { detail } =>
                SynapseKitError::InvalidPayload(detail),
            other => SynapseKitError::InvalidPayload(other.to_string()),
        })
    }

    pub(super) fn check_write(&self, table: &str) -> StorageResult<()> {
        if ["vectors", "vector_generations", "hnsw_graph", "vector_rep_claims"]
            .iter().any(|owned| table.eq_ignore_ascii_case(owned)) {
            self.state.lock().unwrap_or_else(|p| p.into_inner()).poisoned = true;
            return Err(StorageError::TransactionConflict {
                detail: format!("write to SynapseKit table {table} outside a participant"),
            });
        }
        Ok(())
    }

    pub(super) fn close(&self) -> Result<(), SynapseKitError> {
        let mut state = self.state.lock().unwrap_or_else(|p| p.into_inner());
        state.closed = true;
        let outstanding = state.in_flight;
        while state.in_flight {
            state = self.finished.wait(state).unwrap_or_else(|p| p.into_inner());
        }
        if outstanding {
            return Err(SynapseKitError::InvalidPayload("shadow mutation transaction rolled back: a session operation was still running when the body returned".into()));
        }
        if state.poisoned {
            return Err(SynapseKitError::InvalidPayload("shadow mutation transaction rolled back: a session operation was refused".into()));
        }
        Ok(())
    }
}
