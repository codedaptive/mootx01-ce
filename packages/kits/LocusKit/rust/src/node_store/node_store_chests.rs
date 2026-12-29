use crate::error::LocusKitError;
use crate::id_binding::id_eq;
use crate::node::Node;
use engram_lib::chest_placement;
use persistence_kit::predicate::StoragePredicate;
use persistence_kit::types::TypedValue;
use substrate_ml::content_fingerprint;
use uuid::Uuid;

use super::col::col;
use super::{node_from_row, NodeStore, T_NODES};

impl NodeStore {
    // ------------------------------------------------------------------
    // Chests (ADR-026, spec § 12)
    // ------------------------------------------------------------------

    /// The depth of a chest: the internal container below a room. Chests
    /// never nest, so this is also the tree's maximum depth (I-NT-2).
    pub const CHEST_DEPTH: i32 = 3;

    /// The active chests under a room, sorted by name. A chest's name is
    /// its low placement key as 128 lowercase hex characters, so name order
    /// is key order and each chest runs from its own name up to the next.
    /// Empty for a room that has never been re-binned.
    pub fn active_chests(&self, room_id: Uuid) -> Result<Vec<Node>, LocusKitError> {
        let rows = self
            .storage
            .row_store()
            .query(
                T_NODES,
                Some(&StoragePredicate::And(vec![
                    id_eq(col("parent_id"), &room_id),
                    StoragePredicate::Eq(col("depth"), TypedValue::Int(Self::CHEST_DEPTH as i64)),
                    StoragePredicate::Eq(col("lifecycle"), TypedValue::Int(0)),
                ])),
                &[],
                None,
                None,
            )
            .map_err(LocusKitError::Storage)?;
        let mut chests = rows.iter().map(node_from_row).collect::<Result<Vec<_>, _>>()?;
        chests.sort_by(|a, b| a.lookup_name.cmp(&b.lookup_name));
        Ok(chests)
    }

    /// The room a drawer's parent denotes: the node itself when the parent
    /// is a room, its parent when the parent is a chest. Every reader that
    /// needs "the room" from `Drawer.parent_node_id` goes through here, so
    /// chests stay invisible above LocusKit (spec § 12). `None` for an
    /// unknown id or a node that is neither a room nor a chest.
    pub fn room_node_for_parent(&self, parent_id: Uuid) -> Result<Option<Node>, LocusKitError> {
        let node = match self.get_node(parent_id)? {
            Some(n) => n,
            None => return Ok(None),
        };
        if node.depth == 2 {
            return Ok(Some(node));
        }
        if node.depth != Self::CHEST_DEPTH {
            return Ok(None);
        }
        match node.parent_id {
            Some(room_id) => self.get_node(room_id),
            None => Ok(None),
        }
    }

    /// Where a drawer with this content is filed under this room: the room
    /// itself when the room has no chests, otherwise the chest whose low
    /// key is the greatest not above the drawer's placement key, or the
    /// first chest when the key falls below every low key (spec § 12). The
    /// key is over the content fingerprint, never the stored structural
    /// one (ADR-026 D2). One node query and a binary search over names.
    /// `hidden` selects the class of chest a drawer may join: a restricted
    /// or secret drawer joins only hidden chests, every other drawer only
    /// visible ones, so a hidden drawer never moves a visible drawer's
    /// chest boundary (see `chest_name`). With no chest of the drawer's
    /// class the drawer sits on the room until the next re-bin deals it.
    pub fn placement_parent(&self, room_id: Uuid, content: &str, hidden: bool) -> Result<Uuid, LocusKitError> {
        let chests: Vec<Node> = self
            .active_chests(room_id)?
            .into_iter()
            .filter(|c| Self::chest_is_hidden(&c.lookup_name) == hidden)
            .collect();
        if chests.is_empty() {
            return Ok(room_id);
        }
        let hex = chest_placement::key(&content_fingerprint::fingerprint(content)).hex();
        // partition_point: the count of low keys <= hex; the last of them is
        // the chest. Within one low key the ordinal suffixes sort after the
        // bare name, so the last match is the newest range at that key.
        let below = chests.partition_point(|c| Self::chest_low_key_hex(&c.lookup_name) <= hex.as_str());
        Ok(if below == 0 { chests[0].id } else { chests[below - 1].id })
    }

    /// A chest's name: the 128-hex low key of its range, `-hidden` appended
    /// for a chest of restricted or secret drawers, and `-<n>` appended for
    /// the n-th further range at the same low key within one deal.
    ///
    /// Two reasons the bare key is not enough: identical content gives identical
    /// keys, so a deal of 500 identical captures holds two 250-row ranges at one
    /// key and each must be its own chest, or one chest silently holds 500; and
    /// hidden drawers are dealt apart from visible ones so a caller without a
    /// sensitivity grant cannot read hidden content's placement off the boundaries
    /// of the visible chests it can probe. The hex prefix keeps name order equal
    /// to key order within a class.
    pub fn chest_name(low_key_hex: &str, hidden: bool, ordinal: usize) -> String {
        let mut name = low_key_hex.to_string();
        if hidden {
            name.push_str("-hidden");
        }
        if ordinal > 0 {
            name.push_str(&format!("-{ordinal}"));
        }
        name
    }

    /// The low key hex a chest name starts with (everything before the
    /// first `-`).
    pub fn chest_low_key_hex(name: &str) -> &str {
        name.split('-').next().unwrap_or(name)
    }

    /// True when the name marks a chest of restricted or secret drawers.
    pub fn chest_is_hidden(name: &str) -> bool {
        name.contains("-hidden")
    }

    /// The id of the chest named `name` under `room_id`, derived rather
    /// than random so two devices re-binning the same room name the same
    /// chest with the same id and their rows converge under sync (ADR-026
    /// D7). SHA-256 over a fixed prefix, the room id and the name, folded to
    /// a version-5-shaped UUID the same way `deterministic_uuid` folds
    /// drawer ids.
    pub fn chest_id(room_id: Uuid, name: &str) -> Uuid {
        crate::merkle_rollup::deterministic_uuid(&format!("chest:{}:{}", room_id.to_string().to_lowercase(), name))
    }

    /// The chest named `name` (see `chest_name`) under `room_id`, created if
    /// absent or brought back if tombstoned (`create_chest_stamped`). The
    /// stamp is drawn first, so an exhausted clock refuses with nothing written;
    /// an existing or revived chest leaves it unused.
    pub fn create_chest(&self, room_id: Uuid, name: &str, now: i64) -> Result<Node, LocusKitError> {
        let created_hlc = self.generate_hlc(now)?;
        self.create_chest_stamped(room_id, name, now, created_hlc)
    }
}
