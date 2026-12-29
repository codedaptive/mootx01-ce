use crate::drawer::Drawer;
use crate::error::LocusKitError;
use crate::estate::Estate;
use std::collections::{BTreeMap, BTreeSet};

impl Estate {
    /// Resolve the display coordinates for already-authorized drawer parents.
    /// This exposes no drawer content and lets a lower transactional writer
    /// retain the established frame-validation vocabulary.
    pub fn resolve_drawer_node_names(
        &self,
        parent_node_ids: &[String],
    ) -> Result<BTreeMap<String, (String, String)>, LocusKitError> {
        self.store.resolve_node_names(parent_node_ids)
    }

    // -----------------------------------------------------------------------
    // node-name resolution
    // -----------------------------------------------------------------------

    /// Build a `parent_node_id → (wing_name, room_name)` map for the given
    /// drawers by querying the estate's node tree. Supplies the
    /// `BitmapEvaluator::evaluate` node_names parameter: drawers carry no
    /// denormalized wing/room fields, so their placement comes from this map.
    ///
    /// Returns an empty map when `node_store` is `None` (e.g. legacy estates
    /// opened without a node tree). The bitmap evaluator tolerates missing
    /// entries by treating unresolved drawers as matching no wing/room filter.
    pub(super) fn resolve_node_names_for_drawers(
        &self,
        drawers: &[Drawer],
    ) -> BTreeMap<String, (String, String)> {
        // One resolver: the store's `resolve_node_names` walks a parent that
        // is a room or a chest (ADR-026) to (wing, room). An unresolvable
        // store yields an empty map.
        let parent_ids: BTreeSet<String> = drawers
            .iter()
            .filter(|d| !d.parent_node_id.is_empty())
            .map(|d| d.parent_node_id.clone())
            .collect();
        if parent_ids.is_empty() {
            return BTreeMap::new();
        }
        let ids: Vec<String> = parent_ids.into_iter().collect();
        self.store.resolve_node_names(&ids).unwrap_or_default()
    }

    // -----------------------------------------------------------------------
    // Chests (ADR-026, spec § 12)
    // -----------------------------------------------------------------------

    /// The room node named by wing and room, or `None` when either is
    /// absent. Never creates: a read or a re-bin of a room that does not
    /// exist is a caller error, not an occasion to make one.
    pub(crate) fn existing_room_node(&self, wing: &str, room: &str) -> Result<Option<crate::node::Node>, LocusKitError> {
        let ns = match &self.node_store {
            Some(ns) => ns,
            None => return Ok(None),
        };
        let root = match ns.root_node()? {
            Some(r) => r,
            None => return Ok(None),
        };
        let wing_node = match ns.find_node(wing, root.id)? {
            Some(w) => w,
            None => return Ok(None),
        };
        ns.find_node(room, wing_node.id)
    }
}
