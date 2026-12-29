//! `RoomTopicStore`'s constructor, model id, serving generation, basis load
//! and refused report.

use corpus_kit::basis_store::BasisStore;
use corpus_kit::content::content_digest_bytes;
use corpus_kit::{ProviderScopeKind, ScopedModelID};
use persistence_kit::{Column, Storage, StoragePredicate, TypedValue};
use std::sync::Arc;
use synapsekit::VectorStore;

use super::topic_basis::TopicBasis;
use super::{RoomTopicBuildReport, RoomTopicStore};

impl RoomTopicStore {
    pub fn new(storage: Arc<dyn Storage>, vectors: Arc<VectorStore>) -> Self {
        Self { basis: BasisStore::new(storage.clone()), storage, vectors }
    }
    pub fn model_id(room_id: &str) -> Result<String, String> {
        let raw = format!("nmf-v1/{}", room_id.to_lowercase());
        ScopedModelID::parse(&raw, ProviderScopeKind::Room).map(|_| raw)
    }
    pub(super) fn serving(&self, model: &str) -> Result<i64, String> {
        let rows = self.storage.row_store().query("vector_generations",
            Some(&StoragePredicate::Eq(Column::new("vector_generations", "model_id"),
                TypedValue::Text(model.to_string()))), &[], Some(1), None)
            .map_err(|e| format!("{e:?}"))?;
        Ok(match rows.first().and_then(|r| r.get("serving_generation")) {
            Some(TypedValue::Int(value)) => *value, _ => 0,
        })
    }
    pub(super) fn load(&self, model: &str, generation: i64) -> Result<Option<(TopicBasis, String)>, String> {
        if generation <= 0 { return Ok(None); }
        let Some(row) = self.basis.load(&format!("{model}@{generation}"), "1.1.0")
            .map_err(|e| format!("{e:?}"))? else { return Ok(None); };
        let payload = serde_json::from_slice(&row.basis).map_err(|e| e.to_string())?;
        Ok(Some((payload, content_digest_bytes(&row.basis))))
    }
    pub(super) fn refused(count: usize, old: &Option<String>, reason: &str) -> RoomTopicBuildReport {
        RoomTopicBuildReport { requested: count, covered: 0, old_generation: old.clone(),
            new_generation: None, completed: false, reason: Some(reason.into()),
            rank: 0, iterations: 0, reconstruction_error: 0.0 }
    }
}
