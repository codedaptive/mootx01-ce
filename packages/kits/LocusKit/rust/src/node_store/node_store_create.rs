use crate::error::LocusKitError;
use crate::node::Node;
use persistence_kit::storage::Storage;
use persistence_kit::types::TypedValue;
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};
use substrate_types::hlc::{HLCGenerator, HLC};
use uuid::Uuid;

use super::{NodeStore, T_NODES};

impl NodeStore {
    /// Construct over a storage handle. The schema must already be
    /// opened (LocusKitSchema). The HLC generator is optional: None =
    /// top mode (make own node-0 clock, not shared), Some = holder mode.
    pub fn new(storage: Arc<dyn Storage>, hlc: Option<HLCGenerator>) -> Self {
        Self {
            storage,
            hlc: Mutex::new(hlc.unwrap_or_else(|| HLCGenerator::new(0))),
        }
    }

    /// Create the estate root node (depth 0, no parent).
    ///
    /// Enforces I-NT-1: exactly one root. If a root already exists,
    /// returns the existing root.
    pub fn create_root(
        &self,
        display_name: &str,
        now: i64,
    ) -> Result<Node, LocusKitError> {
        // Check if root already exists (I-NT-1).
        if let Some(existing) = self.root_node()? {
            return Ok(existing);
        }

        let lookup_name = Node::normalize_lookup_name(display_name);
        let id = Uuid::new_v4();
        let now_ms = now; // `now` is already epoch-ms
        let created_hlc = crate::stamp::stamp(&mut self.hlc.lock().unwrap(), now_ms)?;

        let mut values = BTreeMap::new();
        values.insert("id".into(), TypedValue::Text(id.to_string()));
        values.insert("display_name".into(), TypedValue::Text(display_name.to_string()));
        values.insert("lookup_name".into(), TypedValue::Text(lookup_name));
        values.insert("depth".into(), TypedValue::Int(0));
        values.insert("lifecycle".into(), TypedValue::Int(0));
        values.insert("created_hlc".into(), TypedValue::Hlc(created_hlc));
        values.insert("created_at".into(), TypedValue::Timestamp(now));
        values.insert("updated_at".into(), TypedValue::Timestamp(now));

        let _ = self
            .storage
            .row_store()
            .insert(T_NODES, values)
            .map_err(LocusKitError::Storage)?;

        self.root_node()?.ok_or_else(|| {
            LocusKitError::DatabaseUnavailable("NodeStore: root creation failed".to_string())
        })
    }

    /// Draw the next HLC stamp from the store's clock. Exposed so callers
    /// outside the store can obtain a stamped HLC without directly accessing
    /// the interior-mutable `hlc` field. An exhausted counter is
    /// `LocusKitError::HlcCounterExhausted`; callers draw before they write.
    pub fn generate_hlc(&self, now_ms: i64) -> Result<HLC, LocusKitError> {
        crate::stamp::stamp(&mut self.hlc.lock().unwrap(), now_ms)
    }
}
