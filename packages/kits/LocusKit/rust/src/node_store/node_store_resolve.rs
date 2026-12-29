use crate::error::LocusKitError;
use crate::id_binding::id_eq;
use crate::node::Node;
use persistence_kit::predicate::StoragePredicate;
use persistence_kit::types::TypedValue;
use std::collections::BTreeMap;
use uuid::Uuid;

use super::col::col;
use super::{node_from_row, NodeStore, T_NODES};

impl NodeStore {
    // ------------------------------------------------------------------
    // Create-on-demand resolution (§7)
    // ------------------------------------------------------------------

    /// Resolve or create a node under the given parent.
    ///
    /// Derives `lookup_name` from `display_name` (§8). Searches for an
    /// active node with that lookup_name under `parent_id`. If found,
    /// returns the existing node (first-casing wins). If absent, creates
    /// a new node. Tombstoned nodes are invisible to resolution (§5).
    ///
    /// Enforces: I-NT-2 (depth = parent.depth + 1, max 3),
    /// I-NT-4 (no duplicate active lookup_name under same parent),
    /// I-NT-5 (parent must exist).
    pub fn create_node(
        &self,
        display_name: &str,
        parent_id: Uuid,
        now: i64,
    ) -> Result<Node, LocusKitError> {
        let lookup_name = Node::normalize_lookup_name(display_name);

        // I-NT-5: parent must exist.
        let parent = self.get_node(parent_id)?.ok_or_else(|| {
            LocusKitError::InvalidContent(format!(
                "NodeStore: parent node {} does not exist (I-NT-5)",
                parent_id
            ))
        })?;

        // I-NT-2: depth = parent.depth + 1, max 3. Depth 3 is a chest, the
        // internal container below a room (ADR-026, LocusKit spec § 12);
        // chests never nest, so nothing sits below depth 3.
        let child_depth = parent.depth + 1;
        if child_depth > 3 {
            return Err(LocusKitError::InvalidContent(format!(
                "NodeStore: depth {} exceeds maximum 3 (I-NT-2)",
                child_depth
            )));
        }

        // Resolution: find active node by lookup_name under this parent.
        if let Some(existing) = self.find_active_node(&lookup_name, parent_id)? {
            return Ok(existing);
        }

        // No active match — create.
        let id = Uuid::new_v4();
        let now_ms = now; // `now` is already epoch-ms
        let created_hlc = crate::stamp::stamp(&mut self.hlc.lock().unwrap(), now_ms)?;

        // Schema declares id/parent_id as text columns, so store as
        // TypedValue::Text to match. A TypedValue::Uuid would bind on
        // PostgreSQL as a native uuid, which a TEXT column refuses
        // (`text = uuid`) or assignment-casts (LOCUSKIT_SPEC § ID binding).
        let mut values = BTreeMap::new();
        values.insert("id".into(), TypedValue::Text(id.to_string()));
        values.insert("parent_id".into(), TypedValue::Text(parent_id.to_string()));
        values.insert("display_name".into(), TypedValue::Text(display_name.to_string()));
        values.insert("lookup_name".into(), TypedValue::Text(lookup_name.clone()));
        values.insert("depth".into(), TypedValue::Int(child_depth as i64));
        values.insert("lifecycle".into(), TypedValue::Int(0));
        values.insert("created_hlc".into(), TypedValue::Hlc(created_hlc));
        values.insert("created_at".into(), TypedValue::Timestamp(now));
        values.insert("updated_at".into(), TypedValue::Timestamp(now));

        // Race safety: the Mutex serialises all writes, so the
        // check-then-insert above is atomic. No concurrent create
        // can interleave between find_active_node and this insert.
        let _ = self
            .storage
            .row_store()
            .insert(T_NODES, values)
            .map_err(LocusKitError::Storage)?;

        // Re-fetch to return the stored node with all columns populated.
        self.find_active_node(&lookup_name, parent_id)?
            .ok_or_else(|| {
                LocusKitError::DatabaseUnavailable(
                    "NodeStore: create-on-demand resolution failed after insert".to_string(),
                )
            })
    }

    /// The active node named `display_name` under `parent_id`, resolved the
    /// way `create_node` resolves (normalised lookup name), without creating
    /// it. `None` when absent.
    pub fn find_node(&self, display_name: &str, parent_id: Uuid) -> Result<Option<Node>, LocusKitError> {
        self.find_active_node(&Node::normalize_lookup_name(display_name), parent_id)
    }

    // ------------------------------------------------------------------
    // Internal helpers
    // ------------------------------------------------------------------

    /// Find an active node by lookup_name under a parent.
    fn find_active_node(
        &self,
        lookup_name: &str,
        parent_id: Uuid,
    ) -> Result<Option<Node>, LocusKitError> {
        let rows = self
            .storage
            .row_store()
            .query(
                T_NODES,
                Some(&StoragePredicate::And(vec![
                    id_eq(col("parent_id"), &parent_id),
                    StoragePredicate::Eq(
                        col("lookup_name"),
                        TypedValue::Text(lookup_name.to_string()),
                    ),
                    StoragePredicate::Eq(col("lifecycle"), TypedValue::Int(0)),
                ])),
                &[],
                Some(1),
                None,
            )
            .map_err(LocusKitError::Storage)?;
        match rows.first() {
            Some(row) => Ok(Some(node_from_row(row)?)),
            None => Ok(None),
        }
    }
}
