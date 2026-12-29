//! The participants of the shadow mutation boundary: allocate, publish, clear and abandon
//! building generations, with their session-registry helpers.

use super::*;

impl VectorStore {
    fn write_session_registry(
        rows: &dyn RowStore, model: &str, serving: i64, shadow: Option<i64>, state: &str,
    ) -> Result<(), SynapseKitError> {
        rows.upsert("vector_generations", BTreeMap::from([
            ("model_id".into(), TypedValue::Text(model.into())),
            ("serving_generation".into(), TypedValue::Int(serving)),
            ("shadow_generation".into(), shadow.map(TypedValue::Int).unwrap_or(TypedValue::Null)),
            ("shadow_state".into(), TypedValue::Text(state.into())),
        ]), &["model_id".into()]).map_err(|e| SynapseKitError::StoreUnavailable(e.to_string()))?;
        Ok(())
    }

    fn session_generation_predicate(table: &str, model: &str, generation: i64) -> StoragePredicate {
        StoragePredicate::all(vec![
            StoragePredicate::Eq(Column::new(table, "model_id"), TypedValue::Text(model.into())),
            StoragePredicate::Eq(Column::new(table, "generation"), TypedValue::Int(generation)),
        ])
    }

    fn clear_session_generation(rows: &dyn RowStore, model: &str, generation: i64) -> Result<usize, SynapseKitError> {
        let deleted = rows.delete("vectors", &Self::session_generation_predicate("vectors", model, generation))
            .map_err(|e| SynapseKitError::StoreUnavailable(e.to_string()))?;
        rows.delete("hnsw_graph", &Self::session_generation_predicate("hnsw_graph", model, generation))
            .map_err(|e| SynapseKitError::StoreUnavailable(e.to_string()))?;
        Ok(deleted)
    }

    /// Allocate building shadows through this store's open session rows, without resident effects.
    pub fn begin_shadow_generation_into(
        &self, model_ids: &[&str], rows: &Arc<dyn RowStore>,
    ) -> Result<HashMap<String, i64>, SynapseKitError> {
        let (session, _operation) = self.shadow_participant(rows)?;
        let mut result = HashMap::new();
        for &model in model_ids {
            let (serving, shadow, state) = Self::session_registry(session.rows.as_ref(), model)?;
            let next = serving.max(shadow.unwrap_or(serving)) + 1;
            if state == "building" && shadow.is_some_and(|shadow| shadow != serving) {
                Self::abandon_shadow_body(&session, &[model])?;
            }
            Self::write_session_registry(session.rows.as_ref(), model, serving, Some(next), "building")?;
            let epoch = self.admission.epoch();
            let mut state = session.state.lock().unwrap_or_else(|p| p.into_inner());
            state.log.push(ShadowEffect::Begin(model.into(), next, epoch));
            state.current.insert(model.into(), (next, epoch));
            result.insert(model.into(), next);
        }
        Ok(result)
    }

    /// Flip building registry rows and delete retired graphs in the caller's shadow session.
    /// Resident publication and HNSW rebuilding remain post-commit caller operations.
    pub fn publish_shadow_registry_into(
        &self, model_ids: &[&str], rows: &Arc<dyn RowStore>,
    ) -> Result<(), SynapseKitError> {
        let (session, _operation) = self.shadow_participant(rows)?;
        for &model in model_ids {
            let (_, shadow, state) = Self::session_registry(session.rows.as_ref(), model)?;
            let Some(generation) = shadow.filter(|_| state == "building") else { continue };
            Self::write_session_registry(session.rows.as_ref(), model, generation, None, "pending-reclaim")?;
            session.rows.delete("hnsw_graph", &StoragePredicate::all(vec![
                StoragePredicate::Eq(Column::new("hnsw_graph", "model_id"), TypedValue::Text(model.into())),
                StoragePredicate::Not(Box::new(StoragePredicate::Eq(
                    Column::new("hnsw_graph", "generation"), TypedValue::Int(generation)))),
            ])).map_err(|e| SynapseKitError::StoreUnavailable(e.to_string()))?;
            let mut state = session.state.lock().unwrap_or_else(|p| p.into_inner());
            state.log.push(ShadowEffect::Publish(model.into(), generation));
            state.current.remove(model);
        }
        Ok(())
    }

    /// Delete only the expected, non-serving building generation; leave its registry unchanged.
    pub fn clear_owned_shadow_generation_into(
        &self, model_id: &str, expected_generation: i64, rows: &Arc<dyn RowStore>,
    ) -> Result<usize, SynapseKitError> {
        let (session, _operation) = self.shadow_participant(rows)?;
        let (serving, shadow, state) = Self::session_registry(session.rows.as_ref(), model_id)?;
        if state != "building" || shadow != Some(expected_generation) || expected_generation == serving {
            return Err(SynapseKitError::InvalidPayload("expected generation is not the owned building shadow".into()));
        }
        let deleted = Self::clear_session_generation(session.rows.as_ref(), model_id, expected_generation)?;
        session.state.lock().unwrap_or_else(|p| p.into_inner()).log.push(ShadowEffect::Clear);
        Ok(deleted)
    }

    /// Abandon building shadows in the open session, retaining their numbers against reissue.
    pub fn abandon_shadow_generation_into(
        &self, model_ids: &[&str], rows: &Arc<dyn RowStore>,
    ) -> Result<HashMap<String, usize>, SynapseKitError> {
        let (session, _operation) = self.shadow_participant(rows)?;
        Self::abandon_shadow_body(&session, model_ids)
    }

    fn abandon_shadow_body(session: &ShadowSession, model_ids: &[&str]) -> Result<HashMap<String, usize>, SynapseKitError> {
        let mut result = HashMap::new();
        for &model in model_ids {
            let (serving, shadow, state) = Self::session_registry(session.rows.as_ref(), model)?;
            let Some(generation) = shadow.filter(|shadow| state == "building" && *shadow != serving) else { continue };
            let deleted = Self::clear_session_generation(session.rows.as_ref(), model, generation)?;
            Self::write_session_registry(session.rows.as_ref(), model, serving, Some(generation), "abandoned")?;
            let mut state = session.state.lock().unwrap_or_else(|p| p.into_inner());
            state.log.push(ShadowEffect::Abandon(model.into()));
            state.current.remove(model);
            if deleted > 0 { result.insert(model.into(), deleted); }
        }
        Ok(result)
    }
}
