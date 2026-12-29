use crate::error::LocusKitError;
use crate::id_binding::id_eq;
use crate::node::Node;
use persistence_kit::predicate::{OrderClause, OrderDirection, StoragePredicate};
use persistence_kit::types::TypedValue;
use std::collections::BTreeMap;
use uuid::Uuid;

use super::col::col;
use super::{node_from_row, NodeStore, T_NODES};

impl NodeStore {
    // ------------------------------------------------------------------
    // Read
    // ------------------------------------------------------------------

    /// Fetch a node by its UUID.
    pub fn get_node(&self, id: Uuid) -> Result<Option<Node>, LocusKitError> {
        let rows = self
            .storage
            .row_store()
            .query(
                T_NODES,
                Some(&id_eq(col("id"), &id)),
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

    /// The estate root node (depth 0, parent_id IS NULL, active).
    pub fn root_node(&self) -> Result<Option<Node>, LocusKitError> {
        let rows = self
            .storage
            .row_store()
            .query(
                T_NODES,
                Some(&StoragePredicate::And(vec![
                    StoragePredicate::IsNull(col("parent_id")),
                    StoragePredicate::Eq(col("depth"), TypedValue::Int(0)),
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

    /// Active children of a node, ordered by lookup_name.
    pub fn child_nodes(&self, parent_id: Uuid) -> Result<Vec<Node>, LocusKitError> {
        let rows = self
            .storage
            .row_store()
            .query(
                T_NODES,
                Some(&StoragePredicate::And(vec![
                    id_eq(col("parent_id"), &parent_id),
                    StoragePredicate::Eq(col("lifecycle"), TypedValue::Int(0)),
                ])),
                &[OrderClause {
                    column: col("lookup_name"),
                    direction: OrderDirection::Ascending,
                }],
                None,
                None,
            )
            .map_err(LocusKitError::Storage)?;
        rows.iter().map(|r| node_from_row(r)).collect()
    }

    // ------------------------------------------------------------------
    // Tombstone (§5)
    // ------------------------------------------------------------------

    /// Tombstone a node. Sets lifecycle = 1, tombstoned_hlc, tombstoned_at.
    pub fn tombstone_node(
        &self,
        id: Uuid,
        now: i64,
    ) -> Result<Option<Node>, LocusKitError> {
        let node = match self.get_node(id)? {
            Some(n) => n,
            None => return Ok(None),
        };

        if node.is_tombstoned() {
            return Ok(Some(node));
        }

        let now_ms = now; // `now` is already epoch-ms
        let t_hlc = crate::stamp::stamp(&mut self.hlc.lock().unwrap(), now_ms)?;

        let mut values = BTreeMap::new();
        values.insert("lifecycle".into(), TypedValue::Int(1));
        values.insert("tombstoned_hlc".into(), TypedValue::Hlc(t_hlc));
        values.insert("tombstoned_at".into(), TypedValue::Timestamp(now));
        values.insert("updated_at".into(), TypedValue::Timestamp(now));

        self.storage
            .row_store()
            .update(
                T_NODES,
                values,
                &id_eq(col("id"), &id),
            )
            .map_err(LocusKitError::Storage)?;

        self.get_node(id)
    }
}
