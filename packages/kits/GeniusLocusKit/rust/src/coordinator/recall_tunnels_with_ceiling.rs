//! `EstateCoordinator::recall_tunnels_with_ceiling`: `including_restricted` forwards to the
//! LocusKit tunnel sensitivity gate's one sanctioned widening: the vault export's private-scope
//! opt-in.
//! `EstateCoordinator::wing_container_node_ids`: The node ids, by tree position, of every active
//! room of `wing` (depth 2) and every active chest under those rooms (depth 3): the children a G5
//! containment edge may carry for that wing.

use super::*;

impl EstateCoordinator {
    /// `including_restricted` forwards to the LocusKit tunnel sensitivity
    /// gate's one sanctioned widening: the vault export's private-scope
    /// opt-in. The default keeps the no-claims Normal-tier ceiling;
    /// secret-tier edges are excluded unconditionally either way.
    pub fn recall_tunnels_with_ceiling(
        &self,
        handle: &EstateHandle,
        wing: &str,
        including_restricted: bool,
    ) -> Result<Vec<Tunnel>, VerbDispatchError> {
        // G1 — read-once-and-freeze. Call tree_edges exactly once here;
        // no provider method is called again during this recall or by any
        // consumer of the returned Vec.
        let all_tree_edges: Vec<(String, String)> =
            if let Some(provider) = self.node_topology_providers.get(handle) {
                provider.tree_edges(None)
            } else {
                // No provider registered: empty tree edge set. Structural
                // lenses see only stored tunnel edges.
                Vec::new()
            };

        let estate = self.estate_for_verb(handle)?;

        // G5 — wing-scoped privacy: the raw tree_edges result covers the FULL
        // estate forest (all wings, all rooms), and the provider is host
        // supplied, so its edges are filtered, never trusted for shape. An edge
        // is kept only when its child is, by position in the estate's own node
        // tree, a room of `wing` or a chest under such a room. Root→wing edges
        // drop out because neither the root nor a wing node is ever in that set;
        // no child is compared by name. Ids that are not nodes of this estate
        // drop out too. These are NodeStore reads, not a second tree_edges
        // call; G1 holds.
        let frozen_tree_edges: Vec<(String, String)> = if all_tree_edges.is_empty() {
            Vec::new()
        } else {
            let members = self
                .wing_container_node_ids(handle, wing)
                .map_err(|e| VerbDispatchError::from(remap("recallTunnels", "", e)))?;
            all_tree_edges
                .into_iter()
                .filter(|(_, child)| {
                    Uuid::parse_str(child).is_ok_and(|id| members.contains(&id))
                })
                .collect()
        };

        let stored_tunnels: Vec<Tunnel> = estate
            .tunnels_from_wing_with_ceiling(wing, including_restricted)
            .map_err(|e| VerbDispatchError::from(remap("recallTunnels", "", e)))?;

        // No tree edges → return stored tunnels only (proved by test
        // co_nt1_no_provider_behaviour_unchanged).
        if frozen_tree_edges.is_empty() {
            return Ok(stored_tunnels);
        }

        // Union: append synthetic containment tunnels from the frozen tree snapshot.
        // Each tree edge (parent, child) becomes a Tunnel with:
        //   - id:              "containment:<parent>:<child>"
        //   - label:           "containment" — the tag a lens uses to weight
        //                       tree-vs-graph edges
        //   - kind:            TunnelKind::References — TunnelKind has no dedicated
        //                       Containment case; `label` is the discriminator
        //   - source_drawer_id / target_drawer_id: the node ids (parent → child)
        //   - filed_at:        i64::MIN — synthetic tunnels have no real capture time;
        //                       i64::MIN keeps synthetic tunnels stable-sortable below real tunnels
        //   - added_by:        "nodeTopologyProvider" — provenance marker
        // All bitmap fields are 0 (default active/normal state).
        let synthetic: Vec<Tunnel> = frozen_tree_edges
            .into_iter()
            .map(|(parent, child)| {
                let mut t = Tunnel::new(
                    format!("containment:{parent}:{child}"),
                    wing.to_string(),
                    "topology".to_string(),
                    wing.to_string(),
                    "topology".to_string(),
                    "containment".to_string(),
                    "nodeTopologyProvider".to_string(),
                    i64::MIN,
                );
                // parent → child direction: source_drawer_id is the parent node id,
                // target_drawer_id is the child node id.
                t.source_drawer_id = Some(parent);
                t.target_drawer_id = Some(child);
                t
            })
            .collect();

        Ok([stored_tunnels, synthetic].concat())
    }

    /// The node ids, by tree position, of every active room of `wing` (depth
    /// 2) and every active chest under those rooms (depth 3): the children a
    /// G5 containment edge may carry for that wing. Read from the estate's
    /// NodeStore: the active root, its active children (the wings), the one
    /// whose display name is `wing` (NodeStore I-NT-4 allows one active
    /// sibling per lookup name), then two levels of active children. The root
    /// and the wing nodes are never members, so a root→wing edge is excluded
    /// whatever the names are. Twin of Swift `GeniusLocusKit.wingContainerNodeIds`.
    /// No node store for the handle, or no root, gives the empty set: no
    /// containment edge is kept (fail closed).
    pub(super) fn wing_container_node_ids(
        &self,
        handle: &EstateHandle,
        wing: &str,
    ) -> Result<std::collections::HashSet<Uuid>, LocusKitError> {
        let mut members = std::collections::HashSet::new();
        let Some(ns) = self.node_stores.get(handle) else {
            return Ok(members);
        };
        let Some(root) = ns.root_node()? else {
            return Ok(members);
        };
        for wing_node in ns.child_nodes(root.id)? {
            if wing_node.display_name != wing {
                continue;
            }
            for room in ns.child_nodes(wing_node.id)? {
                for chest in ns.child_nodes(room.id)? {
                    members.insert(chest.id);
                }
                members.insert(room.id);
            }
        }
        Ok(members)
    }
}
