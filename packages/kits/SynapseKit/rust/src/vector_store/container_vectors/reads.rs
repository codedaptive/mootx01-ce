//! `VectorStore`: nearest containers and centroid contributions.

use super::*;

impl VectorStore {
    /// Rank compatible serving centroids from the caller's admitted revisions.
    pub fn nearest_containers(&self, query: &[f32], span_model_id: &str,
        span_generation: i64, admitted_revisions: &HashMap<String, String>,
        limit: usize) -> Result<Vec<ContainerVectorRow>, SynapseKitError> {
        if limit == 0 || query.is_empty() || query.iter().any(|value| !value.is_finite()) {
            return Ok(Vec::new());
        }
        let _permit = self.admission.ordinary()?;
        if self.serving_generation(span_model_id)? != span_generation {
            return Err(SynapseKitError::InvalidPayload("span generation changed".into()));
        }
        let qnorm = query.iter().map(|x| x*x).sum::<f32>().sqrt();
        if qnorm == 0.0 { return Ok(Vec::new()); }
        let mut output = Vec::new();
        let mut ids: Vec<_> = admitted_revisions.keys().collect();
        ids.sort();
        for id in ids {
            let Some(revision) = admitted_revisions.get(id) else { continue; };
            let model_id = Self::container_model_id(span_model_id, span_generation,
                revision);
            let Some(payload) = self.get_payload(id, 0, &model_id)? else { continue; };
            if payload.kind != VectorKind::Container || payload.bytes.len() != query.len() * 4 {
                continue;
            }
            let values: Vec<f32> = payload.bytes.chunks_exact(4).map(|chunk|
                f32::from_le_bytes([chunk[0],chunk[1],chunk[2],chunk[3]])).collect();
            if values.iter().any(|value| !value.is_finite()) { continue; }
            let norm = values.iter().map(|x| x*x).sum::<f32>().sqrt();
            if norm == 0.0 { continue; }
            let dot = values.iter().zip(query).map(|(a,b)| a*b).sum::<f32>();
            output.push(ContainerVectorRow { node_id: (*id).clone(), coefficients: values,
                score: dot / (norm * qnorm) });
        }
        if self.serving_generation(span_model_id)? != span_generation {
            return Err(SynapseKitError::InvalidPayload("span generation changed".into()));
        }
        output.sort_by(|a,b| b.score.total_cmp(&a.score).then_with(|| a.node_id.cmp(&b.node_id)));
        output.truncate(limit);
        Ok(output)
    }

    /// Current-generation source rows only; signed bit coordinates keep binary
    /// lanes distinct from dense coordinates and kind-3 rows never feed back.
    pub fn centroid_contributions(&self, item_ids: &[String]) -> Result<Vec<CentroidVectorContribution>, SynapseKitError> {
        if item_ids.is_empty() { return Ok(Vec::new()); }
        let _permit = self.admission.ordinary()?;
        let mut ids = item_ids.to_vec(); ids.sort(); ids.dedup();
        let mut output = Vec::new(); let mut generations = HashMap::new();
        let invalid = || SynapseKitError::InvalidPayload("invalid centroid contribution".into());
        for chunk in ids.chunks(256) {
            let predicate = StoragePredicate::In(Column::new("vectors", "item_id"), chunk.iter().map(|s| TypedValue::Text(s.clone())).collect());
            let rows = self.storage.row_store().query("vectors", Some(&predicate), &[], None, None)
                .map_err(|e| SynapseKitError::StoreUnavailable(e.to_string()))?;
            for row in rows {
                let Some(TypedValue::Int(kind)) = row.get("kind") else { continue; }; if *kind == 3 { continue; }
                let (Some(TypedValue::Text(item)), Some(TypedValue::Text(model)), Some(TypedValue::Text(version)),
                    Some(TypedValue::Int(generation)), Some(TypedValue::Int(index)), Some(TypedValue::Int(dim)),
                    Some(TypedValue::Blob(bytes))) = (row.get("item_id"), row.get("model_id"), row.get("model_version"),
                    row.get("generation"), row.get("vector_index"), row.get("dim"), row.get("payload")) else { return Err(invalid()); };
                if *dim <= 0 || *index < 0 { return Err(invalid()); }
                let serving = if let Some(value) = generations.get(model) { *value } else {
                    let value = self.serving_generation(model)?; generations.insert(model.clone(), value); value
                };
                if serving != *generation { continue; }
                let mut content_version = None;
                let coefficients: Vec<f32> = match kind {
                    0 => { if bytes.len() != (*dim as usize + 7) / 8 { return Err(invalid()); }
                        (0..*dim as usize).map(|i| if bytes[i/8] & (1 << (i%8)) == 0 { -1.0 } else { 1.0 }).collect() },
                    1 => { if bytes.len() != *dim as usize * 4 { return Err(invalid()); }
                        bytes.chunks_exact(4).map(|b| f32::from_le_bytes([b[0],b[1],b[2],b[3]])).collect() },
                    2 => { let Some(TypedValue::Float(scale)) = row.get("scale") else { return Err(invalid()); };
                        if bytes.len() != *dim as usize || !scale.is_finite() || *scale < 0.0 { return Err(invalid()); }
                        if let Some(TypedValue::Text(ext)) = row.get("ext") { if !ext.is_empty() {
                            content_version = Some(super::span_vectors::decode_span_ext(ext).ok_or_else(invalid)?.2);
                        } }
                        bytes.iter().map(|b| *b as i8 as f32 * *scale as f32).collect() },
                    _ => return Err(invalid()),
                };
                if !coefficients.iter().all(|v| v.is_finite()) { return Err(invalid()); }
                let slot = if content_version.is_some() { -1 } else { *index };
                let space_id = format!("{}:{model}|{}:{version}|{generation}|{kind}|{slot}|{dim}", model.len(), version.len());
                output.push(CentroidVectorContribution { item_id: item.clone(), model_id: model.clone(), model_version: version.clone(),
                    generation: *generation, space_id, content_version, coefficients, vector_index: *index });
            }
        }
        for (model, generation) in generations { if self.serving_generation(&model)? != generation { return Err(invalid()); } }
        output.sort_by(|a,b| (&a.item_id, &a.space_id, a.vector_index).cmp(&(&b.item_id, &b.space_id, b.vector_index))); Ok(output)
    }
}
