//! `VectorStore`: shadow-session payload writes, their effects, and durable-mutation admission.

use super::*;

impl VectorStore {
    pub(super) fn write_session_payloads(
        &self, batch: &[VectorPayloadInput], rows: &Arc<dyn RowStore>,
    ) -> Result<(), SynapseKitError> {
        let (session, _operation) = self.shadow_participant(rows)?;
        for input in batch {
            input.payload.require_finite(|| format!("add_payloads({}, {})", input.item_id, input.vector_index))?;
        }
        for input in batch {
            let (serving, shadow, state) = Self::session_registry(session.rows.as_ref(), &input.model_id)?;
            let building = shadow.filter(|_| state == "building");
            let generation = building.unwrap_or(serving);
            let id = Uuid::new_v4();
            let bytes = i64::try_from(input.payload.bytes.len())
                .map_err(|e| SynapseKitError::StoreUnavailable(e.to_string()))?;
            session.rows.upsert("vectors", BTreeMap::from([
                ("id".into(), TypedValue::Uuid(id)),
                ("item_id".into(), TypedValue::Text(input.item_id.clone())),
                ("vector_index".into(), TypedValue::Int(i64::from(input.vector_index))),
                ("model_id".into(), TypedValue::Text(input.model_id.clone())),
                ("model_version".into(), TypedValue::Text(input.model_version.clone())),
                ("kind".into(), TypedValue::Int(input.payload.kind.raw())),
                ("dim".into(), TypedValue::Int(i64::from(input.payload.dim))),
                ("payload".into(), TypedValue::Blob(input.payload.bytes.clone())),
                ("scale".into(), input.payload.scale.map(|scale| TypedValue::Float(f64::from(scale))).unwrap_or(TypedValue::Null)),
                ("filed_at".into(), TypedValue::Timestamp(input.filed_at_ms)),
                ("generation".into(), TypedValue::Int(generation)),
            ]), &["item_id".into(), "vector_index".into(), "model_id".into(), "generation".into()])
                .map_err(|e| SynapseKitError::StoreUnavailable(e.to_string()))?;
            let mut state = session.state.lock().unwrap_or_else(|p| p.into_inner());
            let epoch = building.map(|generation| {
                if let Some((current_generation, epoch)) = state.current.get(&input.model_id) {
                    if *current_generation == generation { return *epoch; }
                }
                let epoch = self.admission.epoch();
                state.log.push(ShadowEffect::Inherit(input.model_id.clone(), generation, epoch));
                state.current.insert(input.model_id.clone(), (generation, epoch));
                epoch
            });
            state.log.push(ShadowEffect::Payload {
                model: input.model_id.clone(), generation, row_id: id, bytes, epoch,
            });
        }
        Ok(())
    }

    /// Apply committed session effects, retaining model-scoped publication debt.
    pub(super) fn apply_shadow_effects(&self, session: &ShadowSession) {
        let log = std::mem::take(&mut session.state.lock().unwrap_or_else(|p| p.into_inner()).log);
        let mut state = self.state.lock().unwrap_or_else(|p| p.into_inner());
        let mut inherited = HashMap::new();
        for effect in log {
            match effect {
                ShadowEffect::Begin(model, generation, epoch) => {
                    state.shadow_generations.insert(model.clone(), generation);
                    state.shadow_states.insert(model.clone(), "building".into());
                    state.shadow_payload_bytes.insert(model.clone(), 0);
                    state.shadow_payload_history.insert(model, ShadowPayloadHistory {
                        epoch, generation, pending: HashMap::new(),
                    });
                }
                ShadowEffect::Inherit(model, generation, epoch) => {
                    if let Some(history) = state.shadow_payload_history.get(&model).filter(|h| h.generation == generation) {
                        inherited.insert(epoch, history.epoch);
                    } else {
                        state.shadow_payload_bytes.insert(model.clone(), 0);
                        state.shadow_payload_history.insert(model, ShadowPayloadHistory {
                            epoch, generation, pending: HashMap::new(),
                        });
                    }
                }
                ShadowEffect::Payload { model, generation, row_id, bytes, epoch: Some(epoch) } => {
                    // Fresh session ids never have ordinary staging credit; receipt is a no-op.
                    if let Some(history) = state.shadow_payload_history.get(&model) {
                        debug_assert!(!history.pending.contains_key(&row_id));
                        if history.generation == generation && history.epoch == *inherited.get(&epoch).unwrap_or(&epoch) {
                            *state.shadow_payload_bytes.entry(model).or_insert(0) += bytes;
                        }
                    }
                }
                ShadowEffect::Payload { model, epoch: None, .. } => {
                    Self::mark_publication_owed_locked(&mut state, Some(&[model]));
                    state.store_revision = state.store_revision.wrapping_add(1);
                }
                ShadowEffect::Publish(model, generation) => {
                    state.serving_generations.insert(model.clone(), generation);
                    state.shadow_generations.remove(&model);
                    state.shadow_states.insert(model.clone(), "pending-reclaim".into());
                    Self::bump_hnsw_membership(&mut state, &model);
                    state.float_indices.remove(&model);
                    state.hnsw_indices.remove(&model);
                    Self::mark_publication_owed_locked(&mut state, Some(&[model]));
                    state.index_built = false;
                }
                ShadowEffect::Abandon(model) => {
                    state.shadow_generations.remove(&model);
                    state.shadow_states.remove(&model);
                    state.shadow_payload_bytes.remove(&model);
                    state.shadow_payload_history.remove(&model);
                }
                ShadowEffect::Clear => {}
            }
        }
        state.store_revision = state.store_revision.wrapping_add(1);
    }

    /// Open a durable mutation, holding recovery installs off until the guard drops.
    /// Takes the state lock: never call it with that lock held.
    pub(super) fn begin_durable_mutation(&self) -> Result<DurableMutation<'_>, SynapseKitError> {
        // Every store-issued delete passes through here. Its SQLite notification
        // carries only the row id, so the addresses are recorded before it runs.
        self.ensure_commit_inventory_if_observing()?;
        let mut state = self.state.lock()
            .map_err(|e| SynapseKitError::StoreUnavailable(e.to_string()))?;
        state.store_revision = state.store_revision.wrapping_add(1);
        state.mutations_open += 1;
        Ok(DurableMutation { state: &self.state, finished: &self.mutation_finished, revision: state.store_revision })
    }
}
