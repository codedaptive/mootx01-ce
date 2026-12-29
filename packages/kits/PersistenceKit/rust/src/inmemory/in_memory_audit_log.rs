//! InMemoryAuditLog: the in-memory audit log.

use super::hlc_cmp::hlc_cmp;
use super::state::State;
use crate::audit_log::{AuditEvent, AuditLog};
use crate::error::StorageResult;
use crate::tx_coordinator::TxCoordinator;
use crate::types::RowKey;
use std::sync::{Arc, Mutex};
use substrate_types::hlc::HLC;

// ----- AuditLog -----

pub(super) struct InMemoryAuditLog {
    pub(super) state: Arc<Mutex<State>>,
    /// Shared transaction owner: writes take a `WriteTurn` (see `InMemoryStorage::tx_coord`).
    pub(super) tx_coord: Arc<TxCoordinator>,
}

impl InMemoryAuditLog {
    fn idempotent_key(event: &AuditEvent) -> (RowKey, i64, i32, i32) {
        (
            event.event_id,
            event.hlc.physical_time,
            event.hlc.logical_count,
            event.hlc.node_id,
        )
    }
}

impl AuditLog for InMemoryAuditLog {
    fn append(&self, event: AuditEvent) -> StorageResult<()> {
        // Foreign-write gate: wait while another thread owns an open transaction.
        let _turn = self.tx_coord.write_turn();
        let mut state = self.state.lock().unwrap();
        let key = Self::idempotent_key(&event);
        let already_present = state
            .audit_events
            .iter()
            .any(|e| Self::idempotent_key(e) == key);
        if !already_present {
            state.audit_events.push(event);
        }
        state.audit_table_exists = true;
        Ok(())
    }

    fn append_batch(&self, events: Vec<AuditEvent>) -> StorageResult<()> {
        // Foreign-write gate: wait while another thread owns an open transaction.
        let _turn = self.tx_coord.write_turn();
        for event in events {
            self.append(event)?;
        }
        Ok(())
    }

    fn iterate(
        &self,
        after: Option<HLC>,
        row_id: Option<RowKey>,
        limit: usize,
    ) -> StorageResult<Vec<AuditEvent>> {
        let state = self.state.lock().unwrap();
        let mut events: Vec<AuditEvent> = state.audit_events.clone();
        if let Some(a) = after {
            events.retain(|e| hlc_gt(&e.hlc, &a));
        }
        if let Some(r) = row_id {
            events.retain(|e| e.row_id == r);
        }
        events.sort_by(|x, y| hlc_cmp(&x.hlc, &y.hlc));
        events.truncate(limit);
        Ok(events)
    }

    fn events_for_row(&self, row_id: RowKey) -> StorageResult<Vec<AuditEvent>> {
        let state = self.state.lock().unwrap();
        let mut events: Vec<AuditEvent> = state
            .audit_events
            .iter()
            .filter(|e| e.row_id == row_id)
            .cloned()
            .collect();
        events.sort_by(|x, y| hlc_cmp(&x.hlc, &y.hlc));
        Ok(events)
    }

    fn row_ids_with_audit_verbs(
        &self,
        row_ids: &[RowKey],
        verbs: &[&str],
    ) -> StorageResult<std::collections::HashSet<RowKey>> {
        if row_ids.is_empty() || verbs.is_empty() {
            return Ok(std::collections::HashSet::new());
        }
        // Build look-up sets for O(1) membership tests inside the scan loop.
        let id_set: std::collections::HashSet<RowKey> = row_ids.iter().copied().collect();
        let verb_set: std::collections::HashSet<&str> = verbs.iter().copied().collect();
        let state = self.state.lock().unwrap();
        // Scan the event vec once: collect row_ids that are in the requested
        // set AND have a matching verb. This is the InMemory equivalent of:
        //   SELECT DISTINCT row_id FROM _storagekit_audit
        //   WHERE row_id IN (...) AND verb IN (...)
        let covered: std::collections::HashSet<RowKey> = state
            .audit_events
            .iter()
            .filter(|e| id_set.contains(&e.row_id) && verb_set.contains(e.verb.as_str()))
            .map(|e| e.row_id)
            .collect();
        Ok(covered)
    }

    fn count(&self) -> StorageResult<usize> {
        Ok(self.state.lock().unwrap().audit_events.len())
    }
}

fn hlc_gt(a: &HLC, b: &HLC) -> bool {
    hlc_cmp(a, b) == std::cmp::Ordering::Greater
}
