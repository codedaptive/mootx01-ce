//! `wait_for_observer_drain`: waits until an enabled engine's observer workers
//! have handled every earlier write, with the private helpers it uses.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;
use std::time::{Duration, Instant};

use persistence_kit::{IsolationLevel, Storage, TypedValue};
use uuid::Uuid;

use super::{FederationDrainMarker, FederationObserverDrainError};
use crate::federation::{fed_outbox_delete_entries, fed_outbox_read_batch, FED_OUTBOX_TABLE};
use crate::types::{SyncDirection, SyncManifest};

/// Sleep between outbox reads, so the poll never spins.
const POLL_INTERVAL: Duration = Duration::from_millis(5);

/// Wait until the observer workers of the Federation engine enabled on
/// `storage` with `manifest` have handled every earlier write.
///
/// Guarantee: when this returns `Ok`, every change made by a write call (a
/// row-store write or a `transaction` call) on `storage` that returned before
/// this call, on every push-eligible table of `manifest` (direction not
/// `PullOnly`), has been handled by that table's observer worker, and the
/// worker's outbox append transaction has finished. No marker entry remains in
/// `_fed_outbox`. A write whose call had not returned when the wait began is
/// not covered: it may land before or after the marker.
///
/// It works because each push-eligible table has one observer worker that
/// handles its changes in order, and the storage hands a change to the
/// observer before the write call returns. The wait upserts one marker row per
/// table, polls `_fed_outbox` (sleeping between reads) until every marker's
/// entry is queued, then deletes those entries in one transaction. The marker
/// rows and their `_fed_sync_meta` rows stay in storage.
///
/// Refusals, all before any write, in this order: `MissingMarker`,
/// `MarkerKeyNotUuid`, `MarkerAlreadyQueued`. Then `TimedOut` names the first
/// marked table whose entry did not appear within `timeout`, and a failed
/// storage read or write returns `Storage`. The engine must be enabled on this
/// same storage instance.
pub fn wait_for_observer_drain(
    storage: &Arc<dyn Storage>,
    manifest: &SyncManifest,
    markers: &[FederationDrainMarker],
    timeout: Duration,
) -> Result<(), FederationObserverDrainError> {
    if let Some(table) = manifest.tables.iter().find(|table| {
        table.direction != SyncDirection::PullOnly && !markers.iter().any(|m| m.table == table.name)
    }) {
        return Err(FederationObserverDrainError::MissingMarker { table: table.name.clone() });
    }
    let keyed = markers
        .iter()
        .map(|marker| marker_key(marker).map(|key| (marker, key)))
        .collect::<Result<Vec<_>, _>>()?;
    let row_store = storage.row_store();
    let queued = queued_keys(storage)?;
    if let Some((marker, _)) = keyed.iter().find(|(m, key)| queued.contains(&(m.table.clone(), *key))) {
        return Err(FederationObserverDrainError::MarkerAlreadyQueued { table: marker.table.clone() });
    }
    for marker in markers {
        row_store
            .upsert(&marker.table, marker.row.clone(), &[marker.primary_key_column.clone()])
            .map_err(storage_failure)?;
    }
    let deadline = Instant::now() + timeout;
    loop {
        let queued = queued_keys(storage)?;
        match keyed.iter().find(|(m, key)| !queued.contains(&(m.table.clone(), *key))) {
            None => break,
            Some((marker, _)) if Instant::now() >= deadline => {
                return Err(FederationObserverDrainError::TimedOut { table: marker.table.clone() });
            }
            Some(_) => std::thread::sleep(POLL_INTERVAL),
        }
    }
    let mut by_table: BTreeMap<&str, Vec<Uuid>> = BTreeMap::new();
    for (marker, key) in &keyed {
        by_table.entry(marker.table.as_str()).or_default().push(*key);
    }
    storage
        .transaction(IsolationLevel::Serializable, &mut |txn| {
            for (table, keys) in &by_table {
                fed_outbox_delete_entries(txn, table, keys)?;
            }
            Ok(())
        })
        .map_err(storage_failure)
}

/// The marker's primary-key value as a UUID, from `Uuid` or UUID text.
fn marker_key(marker: &FederationDrainMarker) -> Result<Uuid, FederationObserverDrainError> {
    match marker.row.get(&marker.primary_key_column) {
        Some(TypedValue::Uuid(key)) => Some(*key),
        Some(TypedValue::Text(text)) => Uuid::parse_str(text).ok(),
        _ => None,
    }
    .ok_or_else(|| FederationObserverDrainError::MarkerKeyNotUuid { table: marker.table.clone() })
}

/// Every (table, row key) queued in `_fed_outbox`; parsing the key matches
/// either stored UUID spelling.
fn queued_keys(storage: &Arc<dyn Storage>) -> Result<BTreeSet<(String, Uuid)>, FederationObserverDrainError> {
    let entries = fed_outbox_read_batch(&*storage.row_store(), FED_OUTBOX_TABLE)
        .map_err(|detail| FederationObserverDrainError::Storage { detail })?;
    Ok(entries
        .into_iter()
        .filter_map(|entry| Uuid::parse_str(&entry.row_key).ok().map(|key| (entry.table_name, key)))
        .collect())
}

fn storage_failure(error: persistence_kit::StorageError) -> FederationObserverDrainError {
    FederationObserverDrainError::Storage { detail: error.to_string() }
}
