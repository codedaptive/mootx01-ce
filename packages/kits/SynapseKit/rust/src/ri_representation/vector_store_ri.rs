//! `VectorStore`: storing and searching vectors under an RI representation
//! identity. A child module of `ri_representation` so it calls the private
//! `RIRepresentation::validate_vector` with no wider visibility.

use super::super::{decode_payload, VectorStore};
use super::RIRepresentation;
use crate::{SynapseKitError, VectorKind, VectorMatch, VectorPayload};
use persistence_kit::{Column, OrderClause, OrderDirection, StoragePredicate, TypedValue};

impl VectorStore {
    /// Encode and store a vector under the selected RI representation identity.
    pub fn add_ri_representation(
        &self, item_id: &str, vector_index: u32, vector: &[f32],
        representation: RIRepresentation, filed_at_ms: i64,
    ) -> Result<(), SynapseKitError> {
        // Finite floats only (SPEC B-13g): the typed refusal comes before the
        // profile's own shape check so a NaN reads as NonFiniteVector.
        VectorPayload::require_finite_floats(vector, || format!("add_ri_representation({item_id}, {vector_index})"))?;
        let payload = representation.encode(vector)?;
        let _permit = self.admission.ordinary()?;
        self.add_payload(item_id, vector_index, &payload, representation.model_id(),
            representation.model_version(), filed_at_ms)
    }
    /// Search only compatible serving rows of one RI representation.
    pub fn find_nearest_ri_representation(
        &self, probe: &[f32], representation: RIRepresentation, limit: usize,
        accepting_item_id: impl Fn(&str) -> bool,
    ) -> Result<Vec<VectorMatch>, SynapseKitError> {
        representation.validate_vector(probe)?;
        if limit == 0 { return Ok(Vec::new()); }
        let probe_norm = probe.iter().map(|v| v * v).sum::<f32>().sqrt();
        if !probe_norm.is_finite() { return Err(SynapseKitError::InvalidPayload("RI query norm is not finite".into())); }
        let _permit = self.admission.ordinary()?;
        let generation = self.serving_generation(representation.model_id())?;
        let predicate = StoragePredicate::all(vec![
            StoragePredicate::Eq(Column::new("vectors", "model_id"), TypedValue::Text(representation.model_id().into())),
            StoragePredicate::Eq(Column::new("vectors", "generation"), TypedValue::Int(generation)),
            // The same provider may also persist its binary Engram projection.
            // It is a separate lane and must never enter the numeric RI reader.
            StoragePredicate::Not(Box::new(StoragePredicate::Eq(
                Column::new("vectors", "kind"), TypedValue::Int(VectorKind::Binary.raw())))),
        ]);
        let order = [
            OrderClause::new(Column::new("vectors", "item_id"), OrderDirection::Ascending),
            OrderClause::new(Column::new("vectors", "vector_index"), OrderDirection::Ascending),
        ];
        struct Ranked { item_id: String, vector_index: i64, distance: f32, hash: u64 }
        fn precedes(a: &Ranked, b: &Ranked) -> bool {
            a.distance < b.distance || (a.distance == b.distance &&
                (a.hash, &a.item_id, a.vector_index) < (b.hash, &b.item_id, b.vector_index))
        }
        let mut best: Vec<Ranked> = Vec::new();
        let mut offset = 0;
        const PAGE_SIZE: usize = 256;
        loop {
            let rows = self.storage.row_store().query("vectors", Some(&predicate), &order,
                Some(PAGE_SIZE), Some(offset))
                .map_err(|e| SynapseKitError::StoreUnavailable(e.to_string()))?;
            for row in &rows {
                let item_id = match row.get("item_id") {
                    Some(TypedValue::Text(id)) => id,
                    _ => return Err(SynapseKitError::InvalidPayload("RI row lacks item identity".into())),
                };
                if !accepting_item_id(item_id) { continue; }
                let vector_index = match row.get("vector_index") {
                    Some(TypedValue::Int(index)) if *index >= 0 => *index,
                    _ => return Err(SynapseKitError::InvalidPayload("RI row lacks vector index".into())),
                };
                if !matches!(row.get("model_version"), Some(TypedValue::Text(v)) if v.as_str() == representation.model_version()) {
                    return Err(SynapseKitError::InvalidPayload("RI model version mismatch".into()));
                }
                let payload = decode_payload(row)?;
                let candidate = representation.decode(&payload)?;
                let mut dot = 0.0f32;
                let mut candidate_squared = 0.0f32;
                for i in 0..probe.len() {
                    dot += probe[i] * candidate[i];
                    candidate_squared += candidate[i] * candidate[i];
                }
                let denominator = probe_norm * candidate_squared.sqrt();
                if !dot.is_finite() || !denominator.is_finite() {
                    return Err(SynapseKitError::InvalidPayload("RI stored vector norm is not finite".into()));
                }
                let distance = if denominator > 0.0 { 1.0 - (dot / denominator).clamp(-1.0, 1.0) } else { 1.0 };
                let entry = Ranked { item_id: item_id.clone(), vector_index, distance,
                    hash: crate::engine::fnv1a64(&payload.bytes) };
                if best.len() >= limit && !precedes(&entry, best.last().unwrap()) { continue; }
                let mut insertion = best.len();
                while insertion > 0 && precedes(&entry, &best[insertion - 1]) { insertion -= 1; }
                best.insert(insertion, entry);
                if best.len() > limit { best.pop(); }
            }
            if rows.len() < PAGE_SIZE { break; }
            offset += rows.len();
        }
        if self.serving_generation(representation.model_id())? != generation {
            return Err(SynapseKitError::InvalidPayload("RI serving generation changed during read".into()));
        }
        Ok(best.into_iter().map(|r| VectorMatch { item_id: r.item_id,
            distance: (r.distance * 10_000.0).round() as i32,
            model_id: representation.model_id().into(), generation, score: None }).collect())
    }
}
