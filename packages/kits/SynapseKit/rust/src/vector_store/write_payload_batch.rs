// Over 150 lines: one function body (write_payload_batch, 334 lines with its docs); splitting it would change logic.
//! `VectorStore`: the shared typed-payload batch writer.

use super::*;

impl VectorStore {
    pub(super) fn write_payload_batch(
        &self,
        batch: &[VectorPayloadInput],
        rows: &Arc<dyn RowStore>,
        caller_staging: bool,
    ) -> Result<(), SynapseKitError> {
        if batch.is_empty() {
            return Ok(());
        }
        // Finite floats only (SPEC B-13g): every input is checked before the
        // first row is written, so one bad vector refuses the whole batch.
        for input in batch {
            input.payload.require_finite(|| format!("add_payloads({}, {})", input.item_id, input.vector_index))?;
        }

        let start = std::time::Instant::now();

        let mutation = self.begin_durable_mutation()?;
        // Caller-owned batches use the supplied transaction row store. Its
        // outermost commit, not this method's return, authorizes resident changes.
        let row_store = Arc::clone(rows);
        let mut serving_inputs: Vec<&VectorPayloadInput> = Vec::with_capacity(batch.len());
        // The serving generation each model's serving inputs were routed to.
        let mut serving_generations = GenerationStamp::new();
        for input in batch {
            let id = Uuid::new_v4();
            // Shadow-swap partitioning, per input (each model_id may have a
            // different shadow state — e.g. model A in shadow, model B not).
            // Inputs whose model has an active 'building' shadow land tagged
            // with the shadow generation in the table only; every other input
            // joins `serving_inputs`, the only inputs the resident lanes below
            // see (SPEC B-16a). The registry is read through `rows` only on the
            // model's first routing after open.
            let (write_gen, is_shadow) = {
                let mut state = self.state.lock()
                    .map_err(|e| SynapseKitError::StoreUnavailable(e.to_string()))?;
                let (serving_gen, shadow) =
                    Self::generation_routing_locked(&mut state, &input.model_id, row_store.as_ref())?;
                match shadow {
                    Some(sg) => {
                        Self::stage_shadow_payload_locked(&mut state, &input.model_id, sg, id, input.payload.bytes.len())?;
                        (sg, true)
                    }
                    None => {
                        // A staged serving row is outside the open deferred window's
                        // pending records, so publishing the window owes a recovery.
                        // A shadow row changes no serving lane and adds no debt;
                        // debt already owed stays.
                        if caller_staging && state.deferred_index_active {
                            Self::mark_publication_owed_locked(&mut state, Some(&[input.model_id.clone()]));
                        }
                        (serving_gen, false)
                    }
                }
            };
            if !is_shadow {
                serving_inputs.push(input);
                serving_generations.insert(input.model_id.clone(), write_gen);
            }

            let mut values = BTreeMap::new();
            values.insert("id".to_string(), TypedValue::Uuid(id));
            values.insert("item_id".to_string(), TypedValue::Text(input.item_id.clone()));
            values.insert("vector_index".to_string(), TypedValue::Int(input.vector_index as i64));
            values.insert("model_id".to_string(), TypedValue::Text(input.model_id.clone()));
            values.insert("model_version".to_string(), TypedValue::Text(input.model_version.clone()));
            values.insert("kind".to_string(), TypedValue::Int(input.payload.kind.raw()));
            values.insert("dim".to_string(), TypedValue::Int(input.payload.dim as i64));
            values.insert("payload".to_string(), TypedValue::Blob(input.payload.bytes.clone()));
            match input.payload.scale {
                Some(s) => { values.insert("scale".to_string(), TypedValue::Float(s as f64)); }
                None => { values.insert("scale".to_string(), TypedValue::Null); }
            }
            values.insert("filed_at".to_string(), TypedValue::Timestamp(input.filed_at_ms));
            // generation: shadow writes land tagged with shadow_gen, serving writes with serving_gen.
            values.insert("generation".to_string(), TypedValue::Int(write_gen));
            row_store
                .upsert(
                    "vectors",
                    values,
                    &[
                        "item_id".to_string(),
                        "vector_index".to_string(),
                        "model_id".to_string(),
                        // Conflict columns include generation.
                        "generation".to_string(),
                    ],
                )
                .map_err(|e| SynapseKitError::StoreUnavailable(e.to_string()))?;
            if is_shadow && !caller_staging {
                let mut state = self.state.lock()
                    .map_err(|e| SynapseKitError::StoreUnavailable(e.to_string()))?;
                Self::commit_shadow_payload_locked(&mut state, &input.model_id, write_gen, id);
            }
        }

        if caller_staging { return Ok(()); }

        // 2. Mirror the serving binary rows into the resident array + both
        //    indexes in one amortised pass. Both resident lanes read
        //    `serving_inputs` only: a shadow input touches no resident
        //    structure of the serving generation until
        //    publish_shadow_generation promotes it (SPEC B-16a).
        //
        //    The table keeps the last input at each logical position, so the
        //    kind the batch leaves at a position is its last input's kind. A
        //    binary record is mirrored only where that kind is binary; every
        //    other position the batch wrote has its resident binary slots
        //    retired, so no engram the batch replaced with another kind keeps
        //    serving it (SPEC B-13h change of kind).
        //    `final_inputs` holds the last input at each position and
        //    `serving_positions` each position once, in first-input order.
        let mut final_inputs: std::collections::HashMap<VectorExactKey, &VectorPayloadInput> =
            std::collections::HashMap::with_capacity(serving_inputs.len());
        let mut serving_positions: Vec<VectorExactKey> = Vec::new();
        for input in &serving_inputs {
            let pos = VectorExactKey::new(input.item_id.clone(), input.vector_index, input.model_id.clone());
            if final_inputs.insert(pos.clone(), input).is_none() {
                serving_positions.push(pos);
            }
        }
        let final_kind = |pos: &VectorExactKey| final_inputs.get(pos).map(|input| input.payload.kind);
        let retired_positions: Vec<VectorExactKey> = serving_positions.iter()
            .filter(|pos| final_kind(pos) != Some(VectorKind::Binary)).cloned().collect();
        // Match the table's last upsert at each position before either resident
        // path appends; validation and telemetry still use every original input.
        let binary_records = Self::dedup_last_wins(serving_inputs
            .iter()
            .filter(|i| {
                i.payload.kind == VectorKind::Binary
                    && final_kind(&VectorExactKey::new(i.item_id.clone(), i.vector_index, i.model_id.clone()))
                        == Some(VectorKind::Binary)
            })
            .map(|i| {
                (
                    VectorRecordKey::new(
                        i.item_id.clone(),
                        i.vector_index,
                        i.model_id.clone(),
                        i.model_version.clone(),
                    ),
                    i.payload.bytes.clone(),
                )
            })
            .collect());

        #[cfg(test)]
        self.run_write_mirror_interleave(WriteMirrorSite::Committed)?;

        if !binary_records.is_empty() { self.ensure_commit_observer()?; }
        {
            let mut state = self.state.lock().map_err(|_| {
                SynapseKitError::StoreUnavailable("VectorStore: index mutex poisoned".into())
            })?;

            if !binary_records.is_empty() {
                self.ensure_index_built_locked(&mut state)?;

                if state.deferred_index_active {
                    // Deferred path (bulk write): DEFER the index rebuild to
                    // publish_resident_index(). Replacement detection uses the
                    // incrementally-maintained live-key set, so the whole window
                    // stays O(batch) per call (no per-call snapshot scan).
                    let mut live = state.deferred_live_keys.take().unwrap_or_default();
                    let mut seen_in_batch = std::collections::HashSet::new();
                    let mut new_key_count: u32 = 0;
                    let mut replaced = std::collections::HashSet::new();
                    for (k, _) in &binary_records {
                        let pos = VectorExactKey::new(
                            k.item_id.clone(),
                            k.vector_index,
                            k.model_id.clone(),
                        );
                        if let Some(existing) = live.get(&pos) {
                            // The durable UNIQUE key excludes model_version.
                            // Replace every resident full key at this position.
                            replaced.extend(existing.iter().cloned());
                        } else if !seen_in_batch.contains(&pos) {
                            new_key_count += 1;
                        }
                        seen_in_batch.insert(pos.clone());
                        live.insert(pos, std::iter::once(k.clone()).collect());
                    }
                    if state.array_store.is_some() {
                        // Sidecar present: stage into the resident array store
                        // now, in place and without a sidecar write; the
                        // window's one write happens at publish (`flush`).
                        let store = state.array_store.as_mut().unwrap();
                        store.tombstone_deferred(&replaced);
                        store.append_batch_deferred(&binary_records)?;
                    }
                    // Keep the compact delta in both modes. Small publications
                    // update the resident indexes directly; large publications
                    // materialize the sidecar/current snapshot once.
                    state
                        .deferred_pending_records
                        .extend(binary_records.iter().cloned());
                    state.deferred_replaced_keys.extend(replaced);
                    state.deferred_live_keys = Some(live);
                    state.live_binary_count =
                        state.live_binary_count.saturating_add(new_key_count);
                    state.deferred_index_dirty = true;
                    // Back-pressure: if the memory-only deferred buffer exceeds
                    // DEFERRED_PENDING_LIMIT, flush it now. This bounds peak
                    // memory use to ~limit × record_size while keeping the deferred
                    // window open (mode stays active). The sidecar path is excluded
                    // because sidecar writes are already bounded per append.
                    if state.array_store.is_none()
                        && state.deferred_pending_records.len() > state.deferred_pending_limit
                    {
                        Self::flush_deferred_pending(&mut state)?;
                    }
                    // Indexes intentionally NOT rebuilt and select_index NOT
                    // called: publish_resident_index() does both once at burst end.
                } else {
                    // Immediate path (default — single captures and every direct
                    // caller): rebuild both indexes once from the final snapshot.
                    //
                    // Live keys currently in the array (for replacement detection).
                    let live_keys: std::collections::HashSet<VectorRecordKey> = {
                        let arr = state.brute_force_index.array();
                        (0..arr.count)
                            .filter(|&i| !arr.is_tombstoned(i))
                            .map(|i| arr.keys[i].clone())
                            .collect()
                    };

                    // Both resident paths count logical positions: model_version
                    // is excluded by the durable UNIQUE key (SPEC B-3e).
                    let new_key_count = {
                        let live_positions: std::collections::HashSet<_> = live_keys
                            .iter()
                            .map(|k| (k.item_id.as_str(), k.vector_index, k.model_id.as_str()))
                            .collect();
                        let mut seen_positions = std::collections::HashSet::new();
                        let mut new_position_count: u32 = 0;
                        for (k, _) in &binary_records {
                            let position = (k.item_id.as_str(), k.vector_index, k.model_id.as_str());
                            if seen_positions.insert(position) && !live_positions.contains(&position) {
                                new_position_count += 1;
                            }
                        }
                        new_position_count
                    };

                    if state.array_store.is_some() {
                        // Retire every live full key at a replaced logical position,
                        // including other model versions, in one pass. Append the
                        // deduplicated batch in one pass and write the sidecar once.
                        let batch_positions: std::collections::HashSet<_> = binary_records
                            .iter()
                            .map(|(k, _)| (k.item_id.as_str(), k.vector_index, k.model_id.as_str()))
                            .collect();
                        let replaced: std::collections::HashSet<VectorRecordKey> = live_keys
                            .iter()
                            .filter(|k| batch_positions.contains(
                                &(k.item_id.as_str(), k.vector_index, k.model_id.as_str())))
                            .cloned()
                            .collect();
                        let store = state.array_store.as_mut().unwrap();
                        store.tombstone_deferred(&replaced);
                        store.append_batch(&binary_records)?;
                        let snap = store.snapshot();
                        let (payloads, keys) = Self::array_to_payloads_keys(&snap);
                        state.brute_force_index.build(&payloads, &keys)?;
                        state.mih_index.build(&payloads, &keys)?;
                    } else {
                        // Memory-only: replace matching logical positions, including
                        // other model versions, then build both indexes once.
                        let merged = Self::merge_batch_into_snapshot(
                            &state.brute_force_index.array(),
                            &binary_records,
                        );
                        let (payloads, keys) = Self::array_to_payloads_keys(&merged);
                        state.brute_force_index.build(&payloads, &keys)?;
                        state.mih_index.build(&payloads, &keys)?;
                    }

                    state.live_binary_count =
                        state.live_binary_count.saturating_add(new_key_count);
                    // A write outside a deferred window: the window's live-key
                    // map no longer describes the array.
                    state.deferred_live_keys = None;
                    Self::select_index(&mut state);
                }
            }

            // Change of kind, binary half: retire the resident binary slots
            // of every position the batch left holding another kind.
            Self::retire_binary_positions_locked(&mut state, &retired_positions)?;

            // 3. Float lane (SPEC B-3b, B-13h): the final row at each serving
            //    position enters the resident lanes in this lock section, with
            //    the membership bump. Clean (the store revision is the one this
            //    batch opened at and its mutation is the only one open): no
            //    other write, notification collection or shadow effect touched
            //    the store meanwhile, so the table holds each position's last
            //    input at the routed generation. Contended: another mirror may
            //    have landed in between, so the rows the table holds now are
            //    read back under the lock and applied (mirror order).
            let (float_rows, generations) =
                if state.store_revision == mutation.revision && state.mutations_open == 1 {
                    let rows: Vec<ServingFloatRow> = serving_positions.iter().map(|pos| {
                        let row = final_inputs.get(pos)
                            .map(|input| (input.payload.clone(), input.model_version.clone()));
                        (pos.clone(), row)
                    }).collect();
                    (rows, serving_generations)
                } else {
                    Self::committed_serving_float_rows_locked(&mut state, row_store.as_ref(), &serving_positions)?
                };
            Self::apply_serving_float_rows_locked(&mut state, &float_rows, &generations)?;
        }

        let batch_size = batch.len();
        report!({
            use std::time::{SystemTime, UNIX_EPOCH};
            let elapsed_ms = start.elapsed().as_secs_f64() * 1000.0;
            let ts = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|d| d.as_secs_f64())
                .unwrap_or(0.0);
            let mut tags = std::collections::HashMap::new();
            tags.insert("kit".to_string(), "SynapseKit".to_string());
            tags.insert("batch_size".to_string(), batch_size.to_string());
            StatSample::metric(
                "synapsekit.index.batch_insert_latency_ms".to_string(),
                elapsed_ms,
                tags,
                ts,
            )
        });

        Ok(())
    }
}
