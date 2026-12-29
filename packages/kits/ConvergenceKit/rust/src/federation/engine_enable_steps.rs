use super::*;

impl FederationSyncEngine {
    /// The fallible part of `enable`, in order: ensure the side tables, replay
    /// the schema-skew queue, count the records still held, reload the paired
    /// peers, and start the observer workers. Returns the number of records
    /// still held for a newer schema. Any read error fails enable rather than
    /// becoming a default: an unreadable skew queue leaves its records queued,
    /// and an unreadable `_fed_peers` would otherwise run with no peers and
    /// silently stop sync. The caller stops any observer this started when it
    /// returns an error.
    pub(super) fn enable_steps(&mut self, manifest: &SyncManifest, storage: &Arc<dyn Storage>) -> SyncResult<usize> {
        ensure_fed_sync_meta_table(&**storage).map_err(|e| {
            SyncError::schema_refusal(&e, "ensure _fed_sync_meta")
                .unwrap_or_else(|| SyncError::TransportFailure { detail: format!("ensure _fed_sync_meta: {}", e) })
        })?;
        let row_store = storage.row_store();

        // Schema-skew replay: drain the _fed_pending_skew records whose
        // schema_version equals the now-active manifest version. Echo
        // suppression holds by construction: the observer workers start last,
        // so the apply_record writes cannot re-enter the outbox.
        fed_skew_replay(manifest, storage)?;
        // Records with a STILL-higher schema_version that remain after replay;
        // the caller emits RecordsHeldForMigration for them.
        let still_held = fed_skew_count_held(&row_store)
            .map_err(|e| SyncError::TransportFailure { detail: format!("count _fed_pending_skew: {}", e) })?;

        // Drain-on-enable: report outbox entries that survived from a prior
        // process lifetime. Informational and log-only; the host triggers
        // push() to deliver them, and push() reads without clearing.
        if let Ok(n) = fed_outbox_count(&*row_store, FED_OUTBOX_TABLE) {
            if n > 0 {
                eprintln!("[federation] enable: {} durable outbox entry(ies) survived from prior process — next push() will deliver them", n);
            }
        }

        // Reload previously-paired peers from _fed_peers into a local list,
        // committed only when the read succeeds, so the push gate is populated
        // from the moment the engine reports enabled.
        let mut peers = Vec::new();
        reload_peers(&row_store, &mut peers)
            .map_err(|e| SyncError::TransportFailure { detail: format!("reload _fed_peers: {}", e) })?;

        // Subscribe the observer workers last, before marking enabled, so the
        // write-capture path is live the moment the engine reports enabled and
        // no earlier failure leaves a worker running.
        self.start_observers(manifest, storage)?;
        self.state.paired_peers.extend(peers);
        Ok(still_held)
    }
}

/// Count pending outbox entries. Used by enable() for drain-on-enable logging.
fn fed_outbox_count(
    row_store: &dyn RowStore,
    table: &str,
) -> Result<usize, String> {
    row_store.count(table, None).map_err(|e| e.to_string())
}

/// Return the total number of entries in `_fed_pending_skew`, regardless
/// of schema_version. Used to emit `RecordsHeldForMigration` after replay
/// when higher-version records still remain.
fn fed_skew_count_held(
    row_store: &Arc<dyn RowStore>,
) -> Result<usize, String> {
    row_store
        .count(FED_PENDING_SKEW_TABLE, None)
        .map_err(|e| e.to_string())
}

/// Drain `_fed_peers` into `peers`, appending one `PairedPeer` per row.
///
/// Skips rows with unreadable columns and logs a warning per row. A failed
/// query is returned as an error, which fails `enable()`. Called by `enable()`
/// before marking the engine enabled so the push gate is populated from the
/// moment the engine is ready.
fn reload_peers(
    row_store: &Arc<dyn RowStore>,
    peers: &mut Vec<PairedPeer>,
) -> Result<(), String> {
    let rows = row_store
        .query(FED_PEERS_TABLE, None, &[], None, None)
        .map_err(|e| e.to_string())?;
    let mut loaded = 0usize;
    for row in rows {
        let public_key = match row.get("public_key") {
            Some(TypedValue::Blob(b)) if b.len() == PUBLIC_KEY_LENGTH => {
                let mut arr = [0u8; PUBLIC_KEY_LENGTH];
                arr.copy_from_slice(b);
                arr
            }
            _ => {
                eprintln!(
                    "[ConvergenceKit] reload_peers: row with missing/short public_key — skipped"
                );
                continue;
            }
        };
        let seed_i64 = match row.get("family_seed") {
            Some(TypedValue::Int(i)) => *i,
            _ => {
                eprintln!("[ConvergenceKit] reload_peers: row with unreadable family_seed — skipped");
                continue;
            }
        };
        let dim_i64 = match row.get("family_dimension") {
            Some(TypedValue::Int(i)) => *i,
            _ => {
                eprintln!(
                    "[ConvergenceKit] reload_peers: row with unreadable family_dimension — skipped"
                );
                continue;
            }
        };
        // Reverse the bit-cast: seed stored as i64 bit pattern of the u64 value.
        let seed = u64::from_ne_bytes(seed_i64.to_ne_bytes());
        let dimension = dim_i64 as u32;
        let family = crate::pairing::HyperplaneFamilySpec { seed, dimension };
        peers.push(PairedPeer { public_key, family });
        loaded += 1;
    }
    if loaded > 0 {
        eprintln!("[ConvergenceKit] enable: reloaded {} paired peer(s) from _fed_peers", loaded);
    }
    Ok(())
}
