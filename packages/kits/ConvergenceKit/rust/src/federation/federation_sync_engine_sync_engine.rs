//! `impl SyncEngine for FederationSyncEngine`. Over 150 lines: Rust requires a trait
//! impl in one block, and splitting its methods would add functions.

use super::*;

impl SyncEngine for FederationSyncEngine {
    fn enable(&mut self, manifest: SyncManifest, storage: Arc<dyn Storage>) -> SyncResult<()> {
        if self.state.enabled {
            return Err(SyncError::AlreadyEnabled);
        }
        let inbox = self.relay.register(self.peer_identity.clone());
        self.state.inbox = Some(inbox);
        // Every fallible step runs in `enable_steps`. On an error the inbox is
        // released and any observer worker that started is stopped, so a failed
        // enable leaves nothing running: `enabled` stays false and `storage`
        // stays `None`, so `pair` cannot write into a half-set engine.
        match self.enable_steps(&manifest, &storage) {
            Ok(still_held) => {
                // Emitted only once enable succeeds, so a failed enable
                // announces nothing.
                if still_held > 0 {
                    self.emit(SyncEvent::RecordsHeldForMigration { count: still_held });
                }
                self.state.manifest = Some(manifest);
                self.state.storage = Some(storage);
                self.state.enabled = true;
                Ok(())
            }
            Err(error) => {
                self.stop_observers();
                self.state.inbox = None;
                Err(error)
            }
        }
    }

    fn disable(&mut self) -> SyncResult<()> {
        self.state.enabled = false;
        // Stop the observer workers BEFORE dropping storage so no worker races
        // a late write into the outbox after disable returns.
        self.stop_observers();
        self.state.manifest = None;
        // Do NOT clear the durable _fed_outbox on disable. Outbox entries
        // survive the disable/enable cycle so the next enable() can drain them
        // via push(). This is the "durability across engine reopen" contract.
        // Storage is dropped after the workers are stopped.
        self.state.storage = None;
        self.state.inbox = None;
        self.state.paired_peers.clear();
        Ok(())
    }

    fn push(&mut self) -> SyncResult<SyncReceipt> {
        if !self.state.enabled {
            return Err(SyncError::NotEnabled);
        }
        // Gate on paired peers: without explicit pairing, return empty.
        if self.state.paired_peers.is_empty() {
            return Ok(SyncReceipt::empty());
        }
        // Clone the Arc so the later `&mut self` calls (`emit`, the state
        // updates) have no borrow conflict. The Arc clone is cheap — no data copy.
        let storage = self.state.storage.clone().ok_or(SyncError::NotEnabled)?;

        // Read durable outbox entries. SyncRecords were encoded at observe
        // time; each entry payload is a JSON-encoded SyncRecord. read_batch does
        // NOT delete entries — they remain until confirm is called after successful
        // relay delivery (retain-on-failure contract).
        let outbox_entries = fed_outbox_read_batch(&*storage.row_store(), FED_OUTBOX_TABLE)
            .map_err(|e| SyncError::TransportFailure { detail: format!("push: outbox read: {}", e) })?;

        let mut batch = authorized_outbox_batch(
            self.state.manifest.as_ref().ok_or(SyncError::NotEnabled)?,
            &outbox_entries,
        );
        if batch.is_empty() {
            let receipt = SyncReceipt::now(0, 0, 0);
            self.state.last_push_secs = Some(receipt.timestamp_secs);
            self.emit(SyncEvent::PushCompleted { receipt: receipt.clone() });
            return Ok(receipt);
        }

        // Mint once per push, not per peer, even when filtering changes the payload.
        // A refusal returns before any send or purge: the outbox is retained.
        let batch_hlc = mint_batch_hlc(&self.state.hlc_generator, now_millis())?;
        let sender_pk = self.identity.public_key_bytes();
        let mut any_peer_failed = false;
        let mut accepted_ids = HashSet::new();
        for peer in &self.state.paired_peers {
            // This fresh read defines the send/erasure boundary for this peer.
            // Purge fenced rows, then encode and sign the survivors for handoff.
            filter_fenced_outbound(&*storage.row_store(), &mut batch)?;
            if batch.is_empty() {
                break;
            }
            let payload = serde_json::to_vec(&batch.iter().map(|(_, record)| record).collect::<Vec<_>>())
                .map_err(|e| SyncError::EncodingFailure { detail: e.to_string() })?;
            let signature = self.identity.sign(&envelope_signing_bytes(
                &sender_pk,
                PayloadKind::SyncRecordBatch,
                &payload,
                &batch_hlc,
            ));
            let envelope = SignedEnvelope {
                sender_public_key: sender_pk,
                payload_kind: PayloadKind::SyncRecordBatch,
                payload,
                signature,
                hlc: batch_hlc,
            };
            match self.relay.send_to(&self.peer_identity, &peer.public_key, envelope) {
                // A key may reach an early peer and be fenced before a later one.
                // Keep the union, not fanout or just the final survivors' count.
                Ok(()) => accepted_ids.extend(batch.iter().map(|(id, _)| *id)),
                Err(e) => {
                    eprintln!("[federation] push: relay send_to failed: {} — entries retained for retry", e);
                    any_peer_failed = true;
                }
            }
        }

        // Fenced entries are deleted independently of delivery. Confirm only
        // survivors if every handoff succeeded; any failure retains all survivors.
        // Confirmation deletes entry by entry: an error leaves its row and the
        // remaining rows queued, and fails before the stamp, receipt and event.
        if !any_peer_failed {
            fed_outbox_confirm(
                &*storage.row_store(),
                &batch.iter().map(|(id, _)| *id).collect::<Vec<_>>(),
                FED_OUTBOX_TABLE,
            ).map_err(|e| SyncError::TransportFailure {
                detail: format!("push: outbox confirm: {}", e),
            })?;
        }

        let receipt = SyncReceipt::now(accepted_ids.len(), 0, 0);
        self.state.last_push_secs = Some(receipt.timestamp_secs);
        self.emit(SyncEvent::PushCompleted {
            receipt: receipt.clone(),
        });
        Ok(receipt)
    }

    fn pull(&mut self) -> SyncResult<SyncReceipt> {
        let now_ms = now_millis();
        if !self.state.enabled {
            return Err(SyncError::NotEnabled);
        }
        if self.state.inbox.is_none() {
            return Err(SyncError::NotEnabled);
        }
        let manifest = self.state.manifest.clone().ok_or(SyncError::NotEnabled)?;
        let storage = self.state.storage.clone().ok_or(SyncError::NotEnabled)?;

        // Drain the inbox into an owned buffer.
        let envelopes: Vec<SignedEnvelope> = {
            let inbox = self.state.inbox.as_ref().unwrap();
            let mut out = Vec::new();
            while let Ok(env) = inbox.try_recv() {
                out.push(env);
            }
            out
        };

        let mut pulled = 0;
        let mut conflicts = 0;
        // Count of records held in _fed_pending_skew this pull cycle.
        let mut skew_held_count: usize = 0;
        // Collect row keys per table for the post-apply integrity hook.
        let mut applied_by_table: HashMap<String, Vec<Uuid>> = HashMap::new();
        let mut deleted_by_table: HashMap<String, Vec<Uuid>> = HashMap::new();
        for envelope in envelopes {
            // SECURITY: `envelope.sender_public_key` is a field
            // the sender controls and must never be trusted as the verification
            // key. Resolve the registered peer from the pairing registry using
            // the envelope's claimed key, then carry the REGISTERED key forward
            // for all subsequent checks. `sender_public_key` is advisory: if it
            // matches a registry entry we proceed; if it diverges from the
            // registered key we reject. Trust derives from the pairing registry,
            // not from the envelope's own fields.
            let registered_key: [u8; ed25519_dalek::PUBLIC_KEY_LENGTH] = match self
                .state
                .paired_peers
                .iter()
                .find(|peer| peer.public_key == envelope.sender_public_key)
            {
                Some(p) => p.public_key,
                None => {
                    conflicts += 1;
                    continue; // sender not in pairing registry
                }
            };
            // Advisory-field check: envelope's claimed sender key must equal the
            // registered peer key. The `find` above guarantees this when the
            // peer list is keyed by public key, but the explicit comparison makes
            // the security intent visible: if the lookup mechanism ever changes
            // (e.g. a UUID peer-id lookup returning a different registered key),
            // a mismatch here is a federation-auth rejection, not a silent pass.
            if envelope.sender_public_key != registered_key {
                conflicts += 1;
                continue; // federation-auth: claimed sender key does not match registry
            }

            // Silently ignore pairing control-plane kinds (PairingProposal 0x10,
            // PairingAcceptance 0x11). They are handled out-of-band in pair();
            // their presence in the relay inbox is expected and must not count
            // as a conflict.
            if envelope.payload_kind == PayloadKind::PairingProposal
                || envelope.payload_kind == PayloadKind::PairingAcceptance
            {
                continue;
            }
            // Reject unknown payload kinds to avoid misinterpreting future
            // payload types. Known data-plane kind: SyncRecordBatch. Unknown
            // kinds are counted as conflicts; no panic.
            if envelope.payload_kind != PayloadKind::SyncRecordBatch {
                conflicts += 1;
                continue;
            }

            // Verify signature over canonical bytes (not raw payload).
            // The sender signed envelope_signing_bytes(...); we reproduce
            // the same bytes here. SECURITY: use the REGISTERED peer key
            // (`registered_key`) as the sender key in the canonical bytes
            // and as the verification key — not `envelope.sender_public_key`.
            // The advisory check above confirms they are equal, but trust
            // derives from the pairing registry, not from the envelope.
            let signing_bytes = envelope_signing_bytes(
                &registered_key,               // registered peer key, not envelope claim
                envelope.payload_kind,
                &envelope.payload,
                &envelope.hlc,
            );
            if !verify_signature(&envelope.signature, &signing_bytes, &registered_key) {
                conflicts += 1;
                continue;
            }

            let records: Vec<SyncRecord> = match serde_json::from_slice(&envelope.payload) {
                Ok(r) => r,
                Err(_) => {
                    conflicts += 1;
                    continue;
                }
            };

            for record in &records {
                // Validate kit + schema.
                if record.kit_id != manifest.kit_id {
                    log_refused_record(record, &manifest, "kit mismatch");
                    conflicts += 1;
                    continue;
                }
                // Schema-skew split:
                //
                // Future-schema (sender on newer schema than receiver):
                //   Enqueue in _fed_pending_skew. NOT a conflict — the record is
                //   valid and will be replayed on enable() after the receiver
                //   updates its manifest schema_version to match.
                //
                // Downgrade-apply (sender on OLDER schema than receiver):
                //   Reject. Applying an older-schema record could overwrite
                //   newer-schema columns with missing-field defaults. Count
                //   as conflict so callers know something was skipped.
                //
                // Equal: normal apply path (schema versions match).
                if record.schema_version > manifest.schema_version {
                    let row_store = storage.row_store();
                    if fed_skew_enqueue(&row_store, record, now_ms).is_ok() {
                        skew_held_count += 1;
                    } else {
                        // Enqueue failure (storage error): count as conflict so
                        // the receipt accurately reflects that this record was
                        // not applied.
                        log_refused_record(record, &manifest, "schema-skew hold failed");
                        conflicts += 1;
                    }
                    continue;
                } else if record.schema_version < manifest.schema_version {
                    // Sender is on an older schema than receiver. Applying would
                    // risk clobbering newer-schema columns with missing-field
                    // defaults. Sender must update its schema before retrying.
                    log_refused_record(record, &manifest, "older schema");
                    conflicts += 1;
                    continue;
                }
                // record.schema_version == manifest.schema_version — normal apply.
                // Look up the synced table; reject records for unknown tables.
                let synced_table = match manifest.table_named(&record.table) {
                    Some(t) => t,
                    None => {
                        log_refused_record(record, &manifest, "unknown table");
                        conflicts += 1;
                        continue;
                    }
                };
                // Skip push-only tables on the pull boundary.
                if synced_table.direction == SyncDirection::PushOnly {
                    continue;
                }
                // Apply the record per event kind and conflict policy.
                match apply_record(record, synced_table, &storage) {
                    Ok(()) => {
                        pulled += 1;
                        // Track for post-apply hook: deletes go to deleted_by_table,
                        // inserts/updates go to applied_by_table.
                        if record.event == SyncEventKind::Delete {
                            deleted_by_table
                                .entry(record.table.clone())
                                .or_default()
                                .push(record.row_key);
                        } else {
                            applied_by_table
                                .entry(record.table.clone())
                                .or_default()
                                .push(record.row_key);
                        }
                    }
                    Err(_) => {
                        // The error is not printed: a refusal's detail can carry
                        // the peer's values (a type mismatch names what was sent).
                        log_refused_record(record, &manifest, "apply refused");
                        conflicts += 1;
                    }
                }
            }
        }
        // Emit RecordsHeldForMigration when at least one future-schema record
        // was enqueued this cycle.
        if skew_held_count > 0 {
            self.emit(SyncEvent::RecordsHeldForMigration { count: skew_held_count });
        }

        // Post-apply integrity hook: invoked once per batch when at least
        // one record was applied. A hook error counts as ONE additional conflict
        // but does NOT abort — all records were already applied before the hook
        // ran. The hook runs after apply, so writes made through
        // AppliedBatch.storage are local-origin and reach the outbox.
        if pulled > 0 {
            if let Some(ref hook) = manifest.post_apply_integrity_hook {
                let batch = AppliedBatch {
                    storage: Arc::clone(&storage),
                    applied_by_table,
                    deleted_by_table,
                };
                if hook(&batch).is_err() {
                    conflicts += 1;
                }
            }
        }

        // Tombstone GC: run if the 24 h interval has elapsed since the last sweep.
        // Called on every successful pull; best-effort — a GC failure does not abort
        // the pull or increment conflicts. An unreadable sentinel skips the sweep
        // (gc_if_due returns before compacting), and the next pull tries again.
        let _ = gc_if_due(&storage.row_store(), now_ms);

        let receipt = SyncReceipt {
            pushed: 0,
            pulled,
            conflicts,
            timestamp_secs: now_ms.div_euclid(1000),
        };
        self.state.last_pull_secs = Some(receipt.timestamp_secs);
        self.emit(SyncEvent::RemoteChangesApplied { count: pulled });
        Ok(receipt)
    }

    fn subscribe(&mut self) -> Receiver<SyncEvent> {
        let (tx, rx) = channel();
        self.subscribers.push(tx);
        rx
    }

    fn state(&self) -> SyncState {
        if let Some(ref m) = self.state.manifest {
            if self.state.enabled {
                return SyncState::Enabled {
                    zone: m.zone_identifier.clone(),
                    last_push_secs: self.state.last_push_secs,
                    last_pull_secs: self.state.last_pull_secs,
                };
            }
        }
        SyncState::Disabled
    }
}
