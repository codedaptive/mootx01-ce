//! Chest creation with a stamp the caller drew.

use std::collections::BTreeMap;

use persistence_kit::types::{Column, TypedValue};
use substrate_types::hlc::HLC;
use uuid::Uuid;

use crate::error::LocusKitError;
use crate::id_binding::id_eq;
use crate::node::Node;
use crate::node_store::{NodeStore, T_NODES};

impl NodeStore {
    /// The chest named `name` (see `chest_name`) under `room_id`, created if
    /// absent with `created_hlc` as its stamp. A tombstoned chest with this
    /// derived id is brought back rather than re-inserted, and uses no stamp:
    /// the id is a function of the name, so a later re-bin that produces the
    /// same low key must land on the same row, and a chest carries nothing but
    /// its name, so bringing it back loses no history. (Rooms and wings keep
    /// the no-resurrection guard; chests are the one node kind whose identity
    /// is derived.)
    ///
    /// The caller draws `created_hlc` before any write, so a re-bin that must
    /// stamp several chests is refused whole when the clock cannot draw them all.
    pub(crate) fn create_chest_stamped(&self, room_id: Uuid, name: &str, now: i64, created_hlc: HLC)
        -> Result<Node, LocusKitError> {
        match self.get_node(room_id)? {
            Some(room) if room.depth == 2 => {}
            _ => {
                return Err(LocusKitError::InvalidContent(format!(
                    "NodeStore: chest parent {room_id} is not a room (spec § 12)"
                )))
            }
        }
        let id = Self::chest_id(room_id, name);
        let by_id = id_eq(Column::new(T_NODES, "id"), &id);
        if let Some(existing) = self.get_node(id)? {
            if existing.is_active() {
                return Ok(existing);
            }
            let mut values = BTreeMap::new();
            values.insert("lifecycle".into(), TypedValue::Int(0));
            values.insert("tombstoned_hlc".into(), TypedValue::Null);
            values.insert("tombstoned_at".into(), TypedValue::Null);
            values.insert("updated_at".into(), TypedValue::Timestamp(now));
            self.storage
                .row_store()
                .update(T_NODES, values, &by_id)
                .map_err(LocusKitError::Storage)?;
            return self.get_node(id)?.ok_or_else(|| {
                LocusKitError::DatabaseUnavailable(format!("NodeStore: chest {id} vanished after revival"))
            });
        }
        let mut values = BTreeMap::new();
        values.insert("id".into(), TypedValue::Text(id.to_string()));
        values.insert("parent_id".into(), TypedValue::Text(room_id.to_string()));
        values.insert("display_name".into(), TypedValue::Text(name.to_string()));
        values.insert("lookup_name".into(), TypedValue::Text(Node::normalize_lookup_name(name)));
        values.insert("depth".into(), TypedValue::Int(Self::CHEST_DEPTH as i64));
        values.insert("lifecycle".into(), TypedValue::Int(0));
        values.insert("created_hlc".into(), TypedValue::Hlc(created_hlc));
        values.insert("created_at".into(), TypedValue::Timestamp(now));
        values.insert("updated_at".into(), TypedValue::Timestamp(now));
        self.storage
            .row_store()
            .insert(T_NODES, values)
            .map_err(LocusKitError::Storage)?;
        self.get_node(id)?.ok_or_else(|| {
            LocusKitError::DatabaseUnavailable("NodeStore: chest create failed after insert".to_string())
        })
    }
}
