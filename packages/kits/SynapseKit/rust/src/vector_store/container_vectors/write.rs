//! `VectorStore`: writing and deleting container vectors.

use super::*;

impl VectorStore {
    pub fn container_model_id(span_model_id: &str, span_generation: i64,
        revision: &str) -> String {
        format!("{span_model_id}:container:g{span_generation}:{revision}")
    }

    /// Store one centroid under its node id as the one-element case of `write_container_vectors`.
    /// A write refused for a span generation change writes no row; resident bookkeeping can fail
    /// after the row commits.
    pub fn upsert_container_vector(&self, node_id: &str, span_model_id: &str,
        span_generation: i64, revision: &str, model_version: &str, coefficients: &[f32],
        filed_at_ms: i64) -> Result<(), SynapseKitError> {
        if coefficients.is_empty() {
            return Err(SynapseKitError::InvalidPayload("invalid container centroid".into()));
        }
        VectorPayload::require_finite_floats(coefficients, || format!("upsert_container_vector({node_id})"))?;
        self.write_container_vectors(&[ContainerVectorWrite::Upsert {
            node_id: node_id.into(), span_model_id: span_model_id.into(), span_generation,
            revision: revision.into(), model_version: model_version.into(), coefficients: coefficients.to_vec(),
        }], filed_at_ms)
    }

    /// Apply a batch of container-vector writes in ONE storage transaction, so a caller that
    /// publishes many containers at once (the centroid fold of one span-encode batch) pays one
    /// commit and one WAL autocheckpoint check instead of one per container. The writes apply in
    /// order. A single `upsert_container_vector` is the one-element case of this batch, and each
    /// delete has the effect of `delete_container_vector`. The resident bookkeeping of the deletes,
    /// and of the upserts' change of kind (SPEC B-13h), runs after the commit. A failure inside the
    /// transaction rolls every row back.
    /// An empty upsert (`InvalidPayload`), one holding a NaN or infinite coefficient
    /// (`NonFiniteVector`, SPEC B-13g), or one whose span generation is not (or stops being) the
    /// serving one, is refused and no row is written. The final serving-generation check runs
    /// inside the transaction, against the registry row read through the block's own store rather
    /// than this store's cache, so a refusal there rolls every row back too.
    pub fn write_container_vectors(&self, writes: &[ContainerVectorWrite], filed_at_ms: i64) -> Result<(), SynapseKitError> {
        if writes.is_empty() { return Ok(()); }
        // Every (span model, generation) the upserts publish under, checked against the serving
        // generation before the transaction and again inside it, after the writes.
        let mut published = std::collections::BTreeSet::new();
        for write in writes {
            if let ContainerVectorWrite::Upsert { node_id, span_model_id, span_generation, coefficients, .. } = write {
                if coefficients.is_empty() {
                    return Err(SynapseKitError::InvalidPayload("invalid container centroid".into()));
                }
                VectorPayload::require_finite_floats(coefficients, || format!("write_container_vectors({node_id})"))?;
                published.insert((span_model_id.clone(), *span_generation));
            }
        }
        let _permit = self.admission.ordinary()?;
        for (model, generation) in &published {
            if self.serving_generation(model)? != *generation {
                return Err(SynapseKitError::InvalidPayload("span generation changed".into()));
            }
        }
        let deletes: Vec<(String, String)> = writes.iter().filter_map(|w| match w {
            ContainerVectorWrite::Delete { node_id, span_model_id, span_generation, revision } =>
                Some((node_id.clone(), Self::container_model_id(span_model_id, *span_generation, revision))),
            _ => None,
        }).collect();
        // As `delete_vector`: publish an in-flight deferred burst first so the resident index holds
        // every appended vector before anything is tombstoned.
        if !deletes.is_empty() { self.publish_if_deferred_dirty()?; }
        let _mutation = self.begin_durable_mutation()?;
        // The serving positions the upserts write: a container row replaces any binary or float
        // row at its key, so those positions leave the resident lanes after the commit (SPEC
        // B-13h change of kind). Filled by the block, which starts it afresh on every run.
        let mut upserted: Vec<VectorExactKey> = Vec::new();
        // One transaction block: another thread's write waits for it to end instead of joining
        // it, and every write goes through the block's own row store (PERSISTENCEKIT_SPEC B-2a).
        with_transaction(
            self.storage.as_ref(),
            IsolationLevel::Serializable,
            |txn| {
                upserted.clear();
                let row_store = txn.row_store();
                for write in writes {
                    match write {
                        ContainerVectorWrite::Upsert { node_id, span_model_id, span_generation, revision, model_version, coefficients } => {
                            let payload = VectorPayload { kind: VectorKind::Container, dim: coefficients.len() as u32,
                                bytes: coefficients.iter().flat_map(|value| value.to_le_bytes()).collect(), scale: None };
                            let model_id = Self::container_model_id(span_model_id, *span_generation, revision);
                            let is_shadow = self.upsert_vector_row(node_id, 0, &payload, &model_id, model_version,
                                filed_at_ms, Some(&row_store))?;
                            if !is_shadow {
                                upserted.push(VectorExactKey::new(node_id.clone(), 0, model_id));
                            }
                        }
                        ContainerVectorWrite::Delete { node_id, span_model_id, span_generation, revision } => {
                            row_store.delete("vectors", &super::row_predicate(node_id, 0,
                                &Self::container_model_id(span_model_id, *span_generation, revision)))
                                .map_err(|e| SynapseKitError::StoreUnavailable(e.to_string()))?;
                        }
                    }
                }
                // A publish that retired a span generation after the check above (in this
                // process or another) is visible here: the registry row is read through the
                // block's store, not this store's cache, and a refusal rolls back every write
                // the block made.
                for (model, generation) in &published {
                    if Self::registry_serving_generation(row_store.as_ref(), model)? != *generation {
                        return Err(SynapseKitError::InvalidPayload("span generation changed".into()));
                    }
                }
                Ok(())
            },
            |e| SynapseKitError::StoreUnavailable(e.to_string()),
        )?;
        for (node_id, model_id) in &deletes { self.forget_resident(node_id, 0, model_id)?; }
        if !upserted.is_empty() {
            let mut state = self.state.lock().map_err(|_| {
                SynapseKitError::StoreUnavailable("VectorStore: index mutex poisoned".into())
            })?;
            Self::retire_binary_positions_locked(&mut state, &upserted)?;
            let models: std::collections::BTreeSet<&str> = upserted.iter().map(|pos| pos.model_id.as_str()).collect();
            for model_id in models { Self::drop_float_lane_locked(&mut state, model_id); }
        }
        Ok(())
    }

    pub fn delete_container_vector(&self, node_id: &str, span_model_id: &str,
        span_generation: i64, revision: &str) -> Result<(), SynapseKitError> {
        self.delete_vector(node_id,
            &Self::container_model_id(span_model_id, span_generation, revision))
    }
}
