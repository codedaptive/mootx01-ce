// derivation_sync_storage/observer_entry.rs — ObserverEntry, one stream's ordered input, output and retry
// state, and its tick.

use super::sync_helpers::tombstone;
use super::{DerivationSyncFailure, DerivationSyncStorage, FailureReporter, Inner, PendingRetraction};
use convergence_kit::outbound_authorization::OutboundSyncAuthorizing;
use persistence_kit::*;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::mpsc::{Receiver, Sender, TryRecvError};
use std::sync::{Arc, Weak};
use std::time::Instant;

/// One stream's ordered input, output and retry state. The strong reporter can report
/// abandoned sources even after the storage owner drops.
pub(super) struct ObserverEntry {
    pub(super) upstream: Receiver<TableChange>,
    pub(super) sources: Receiver<TableChange>,
    pub(super) tx: Sender<TableChange>,
    pub(super) pending: BTreeMap<String, PendingRetraction>,
    pub(super) table: String,
    pub(super) owner: Weak<Inner>,
    pub(super) reporter: Arc<FailureReporter>,
}
impl ObserverEntry {
    /// Drains upstream in arrival order, then scans source changes and due retries.
    /// `None` ends the stream; `Some` records whether the tick did work. The strong
    /// storage owner is held only during this call, never across the driver's sleep.
    /// The driver catches panics from storage, access checks or reporters and ends only this stream.
    pub(super) fn tick(&mut self) -> Option<bool> {
        let inner = self.owner.upgrade()?;
        let storage = DerivationSyncStorage { inner };
        let mut worked = false;
        loop {
            let change = match self.upstream.try_recv() {
                Ok(change) => change,
                Err(TryRecvError::Empty) => break,
                Err(TryRecvError::Disconnected) => return None,
            };
            worked = true;
            let outgoing = if change.event == StorageEvent::Delete {
                change.row_key.map(|id|tombstone(&self.table,id,change.origin))
            } else if crate::derivation_sync_local_only_update::is_local_only_update(&change) {
                None
            } else {
                let decision = match change.values.as_ref() {
                    Some(values) => storage.permits_outbound(&self.table,values),
                    None => Ok(false),
                };
                match decision {
                    Ok(true) => Some(change),
                    Ok(false) if change.event == StorageEvent::Update =>
                        change.row_key.map(|id|tombstone(&self.table,id,change.origin)),
                    Ok(false) => None,
                    Err(error) => {
                        (storage.inner.reporter)(&DerivationSyncFailure::AuthorizerError {
                            table: self.table.clone(), row_key: change.row_key,
                            event: change.event, detail: error.to_string(),
                        });
                        None
                    },
                }
            };
            if let Some(change) = outgoing { if self.tx.send(change).is_err() { return None } }
        }
        let mut changed_sources = BTreeSet::new();
        for source in self.sources.try_iter() {
            worked = true;
            if source.origin == ChangeOrigin::SyncApply { continue; }
            if let Some(TypedValue::Text(id)) = source.values.as_ref().and_then(|values|values.get("id")) {
                changed_sources.insert(id.clone());
            } else if let Some(id) = source.row_key {
                changed_sources.insert(id.to_string().to_uppercase());
                changed_sources.insert(id.to_string());
            }
        }
        let now = Instant::now();
        changed_sources.extend(self.pending.iter().filter(|(_,retry)|retry.next_attempt <= now)
            .map(|(source,_)|source.clone()));
        for source in changed_sources {
            worked = true;
            let mut disconnected = false;
            let result = storage.retractions(&self.table,&source,|change| {
                if self.tx.send(change).is_err() { disconnected = true; }
            });
            if disconnected { return None }
            match result {
                Ok(()) => { self.pending.remove(&source); },
                Err(error) => {
                    let attempt = self.pending.get(&source).map_or(1,|retry|retry.attempt.saturating_add(1));
                    self.pending.insert(source.clone(),PendingRetraction::after_failure(attempt,Instant::now()));
                    (storage.inner.reporter)(&DerivationSyncFailure::RetractionLookupFailed {
                        table: self.table.clone(), source_id: source, attempt, detail: error.to_string(),
                    });
                },
            }
        }
        Some(worked)
    }

    /// Attempts to report each still-pending source once through the captured reporter.
    /// The driver catches a reporter panic here on both normal and panicking tick exits;
    /// remaining abandonment reports are best-effort if the reporter itself panics.
    pub(super) fn finish(self) {
        for (source_id, retry) in self.pending {
            (self.reporter)(&DerivationSyncFailure::RetractionAbandoned {
                table: self.table.clone(), source_id, attempts: retry.attempt,
            });
        }
    }
}
